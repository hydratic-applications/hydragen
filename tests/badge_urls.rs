use base64::{Engine as _, engine::general_purpose::STANDARD};
use hydragen::{
    LayerManifestFormat,
    badges::{
        self, DeliveryError, Error, MAX_QUERY_PAIRS, MAX_URL_BYTES, PublicSourceUrl, ResourceLimit,
        Style,
    },
    layer_manifest::schema,
};
use url::Url;

fn value(url: &Url, key: &str) -> String {
    url.query_pairs()
        .find(|(name, _)| name == key)
        .unwrap_or_else(|| panic!("missing query key {key}"))
        .1
        .into_owned()
}

// Independent original artwork bytes: do not derive this expectation from the
// implementation's maintained asset or any planning document.
const EXPECTED_ICON: &str = concat!(
    "<svg width=\"1024\" height=\"1024\" viewBox=\"0 0 1024 1024\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\">\n",
    "<path d=\"M768 512C909.385 512 1024 626.615 1024 768C1024 909.385 909.385 1024 768 1024C626.615 1024 512 909.385 512 768C512 726.44 521.903 687.192 539.479 652.489L711.499 824.509C742.741 855.75 793.394 855.75 824.636 824.509C855.878 793.267 855.878 742.613 824.636 711.371L652.658 539.394C687.32 521.871 726.507 512 768 512ZM652.658 539.394C603.931 564.027 564.148 603.782 539.479 652.489L371.51 484.52C420.217 459.851 459.972 420.069 484.605 371.341L652.658 539.394ZM256 0C397.385 0 512 114.615 512 256C512 297.493 502.128 336.68 484.605 371.341L312.635 199.37C281.393 168.128 230.739 168.128 199.497 199.37C168.255 230.612 168.255 281.265 199.497 312.507L371.51 484.52C336.807 502.095 297.56 512 256 512C114.615 512 0 397.385 0 256C0 114.615 114.615 0 256 0Z\" fill=\"#15C8EB\"/>\n",
    "</svg>\n",
);

fn presentation(url: &Url, style: Style) {
    assert_eq!(url.scheme(), "https");
    assert_eq!(url.host_str(), Some("img.shields.io"));
    assert_eq!(value(url, "label"), "Hydragen");
    assert_eq!(value(url, "style"), style.as_str());
    assert_eq!(value(url, "labelColor"), "20262e");
    assert_eq!(value(url, "color"), "20262e");
    assert!(url.query_pairs().all(|(key, _)| key != "logoColor"));
    let logo = value(url, "logo");
    let encoded = logo.strip_prefix("data:image/svg+xml;base64,").unwrap();
    assert_eq!(STANDARD.decode(encoded).unwrap(), EXPECTED_ICON.as_bytes());
}

#[test]
fn identity_and_original_artwork_are_fixed() {
    assert_eq!(badges::ICON, EXPECTED_ICON.as_bytes());
    assert_eq!(
        badges::DESTINATION,
        "https://github.com/hydratic-applications/hydragen"
    );
    assert_eq!(badges::LABEL, "Hydragen");
    assert_eq!(badges::ALT_TEXT, "Declared Hydragen support");
    assert_eq!(Style::default(), Style::Flat);
    assert_eq!(
        Style::ALL.map(Style::as_str),
        ["flat", "flat-square", "plastic", "for-the-badge", "social"]
    );
}

#[test]
fn stored_text_preserves_complete_validated_values_for_every_style() {
    for declaration in [
        "=0.1.0",
        "=99.4.2",
        ">=1.4.2 <2.0.0",
        ">=1.4.2    <2.0.0",
        "=1.0.0-rc.1+build.7",
        "=1.0.0-RC.1+Build.007",
        "=1000000000000000000000000000000.0.0+local",
    ] {
        for style in Style::ALL {
            let badge = badges::stored_text(declaration, style).unwrap();
            let url = badge.as_url();
            assert_eq!(url.path(), "/static/v1");
            assert_eq!(value(url, "message"), declaration);
            assert!(!badge.as_str().contains('+'));
            if declaration.contains('+') {
                assert!(badge.as_str().contains("%2B"));
            }
            if declaration.contains(' ') {
                assert!(badge.as_str().contains("%20"));
            }
            presentation(url, style);
            // Native for-the-badge may uppercase at render time, but the URL
            // must never pre-transform case-sensitive source spelling.
        }
    }
}

#[test]
fn every_public_format_route_and_style_uses_the_explicit_encoded_source() {
    let source_text = "https://raw.githubusercontent.com/owner/repo/refs/heads/feature%2Fbadges/layer.yaml?raw=true&view=source";
    let source = PublicSourceUrl::parse_shape(source_text).unwrap();
    for (format, route) in [
        (LayerManifestFormat::Yaml, "yaml"),
        (LayerManifestFormat::Yml, "yaml"),
        (LayerManifestFormat::Toml, "toml"),
        (LayerManifestFormat::Json, "json"),
    ] {
        for style in Style::ALL {
            let badge = badges::public_dynamic(format, &source, style).unwrap();
            assert_eq!(badge.as_url().path(), format!("/badge/dynamic/{route}"));
            assert_eq!(value(badge.as_url(), "url"), source_text);
            assert_eq!(value(badge.as_url(), "query"), "$.hydragen");
            assert!(badge.as_str().contains("%252F"));
            assert!(badge.as_str().contains("%3Fraw%3Dtrue%26view%3Dsource"));
            assert!(
                badge
                    .as_url()
                    .query_pairs()
                    .all(|(key, _)| key != "message")
            );
            presentation(badge.as_url(), style);
        }
    }
    assert_eq!(
        badges::public_dynamic(LayerManifestFormat::Jsonc, &source, Style::Flat),
        Err(Error::Delivery(DeliveryError::UnsupportedDynamicFormat))
    );
}

#[test]
fn declaration_content_errors_remain_distinct_from_delivery_limits() {
    for declaration in [
        "",
        "1.2.3",
        "=01.2.3",
        "=1.0.0-01",
        "^1.2.3",
        " =1.2.3",
        "=1.2.3 ",
        "=1.2.3\n",
        ">=2.0.0 <2.0.0",
        ">=3.0.0 <2.0.0",
        ">=1.0.0\t<2.0.0",
    ] {
        assert!(
            matches!(
                badges::stored_text(declaration, Style::Flat),
                Err(Error::Content(_))
            ),
            "{declaration:?}"
        );
    }
    let setup = schema::Error::Setup {
        message: "schema preparation failed".into(),
        detail: None,
    };
    assert_eq!(Error::from(setup.clone()), Error::Setup(setup));
}

#[test]
fn association_errors_keep_their_structured_kind_and_source() {
    use std::error::Error as _;

    let association = schema::AssociationError::Orphan {
        instance_path: "/answers/orphan".into(),
        key: "orphan".into(),
        available_keys: Vec::new(),
    };
    let error = Error::from(schema::Error::Association(Box::new(association.clone())));
    assert_eq!(error, Error::Association(Box::new(association.clone())));
    assert_eq!(
        error
            .source()
            .unwrap()
            .downcast_ref::<schema::AssociationError>(),
        Some(&association)
    );
    assert_eq!(error.to_string(), association.to_string());
}

#[test]
fn unsafe_and_malformed_source_shapes_are_refused_without_network_probes() {
    for source in [
        "http://raw.example.com/layer.yaml",
        "https://user:password@raw.example.com/layer.yaml",
        "https://raw.example.com:8443/layer.yaml",
        "https://127.0.0.1/layer.yaml",
        "https://[::1]/layer.yaml",
        "https://localhost/layer.yaml",
        "https://host.local/layer.yaml",
        "https://raw.example.com/layer.yaml#fragment",
        "https://raw.example.com/layer.yaml?token=secret",
        "https://raw.example.com/layer.yaml?X-Amz-Signature=secret",
        "https://raw.example.com/layer.yaml\n",
        "https://raw.example.com/a b/layer.yaml",
        "https://raw.example.com/a/../layer.yaml",
        "https://raw.example.com/a/%2E%2e/layer.yaml",
        "https://raw.example.com/%00/layer.yaml",
        "https://raw.example.com/%5C/layer.yaml",
        "https://raw.example.com/%xx",
        "https://raw.example.com/%",
    ] {
        assert!(PublicSourceUrl::parse_shape(source).is_err(), "{source:?}");
    }
    // Shape validation neither promises public access nor verifies the ref/file.
    PublicSourceUrl::parse_shape("https://nonexistent.example.com/future/layer.yaml").unwrap();
}

#[test]
fn duplicate_identity_message_and_source_keys_are_never_chosen_arbitrarily() {
    for key in [
        "label",
        "message",
        "url",
        "source",
        "query",
        "logo",
        "style",
        "color",
        "labelColor",
        "logoColor",
        "link",
    ] {
        let text = format!("https://img.shields.io/static/v1?{key}=first&{key}=second");
        assert_eq!(
            badges::parse_url(&text),
            Err(Error::Delivery(DeliveryError::DuplicateQueryKey(
                key.into()
            )))
        );
    }
    assert_eq!(
        badges::parse_url("https://img.shields.io/static/v1?message=one&%6Dessage=two"),
        Err(Error::Delivery(DeliveryError::DuplicateQueryKey(
            "message".into()
        )))
    );
    assert!(matches!(
        badges::parse_url("https://img.shields.io/static/v1?message=%FF"),
        Err(Error::Delivery(DeliveryError::InvalidQueryEncoding))
    ));
}

#[test]
fn encoded_input_output_and_query_counts_are_bounded_without_truncation() {
    let prefix = "https://img.shields.io/static/v1?x=";
    let at_limit = format!("{prefix}{}", "a".repeat(MAX_URL_BYTES - prefix.len()));
    assert_eq!(
        badges::parse_url(&at_limit).unwrap().as_str().len(),
        MAX_URL_BYTES
    );
    assert_eq!(
        badges::parse_url(&(at_limit + "a")),
        Err(Error::Resource(ResourceLimit::UrlBytes))
    );
    let pairs = (0..MAX_QUERY_PAIRS)
        .map(|index| format!("x{index}=value"))
        .collect::<Vec<_>>()
        .join("&");
    let at_limit = format!("https://img.shields.io/static/v1?{pairs}");
    badges::parse_url(&at_limit).unwrap();
    assert_eq!(
        badges::parse_url(&(at_limit + "&extra=value")),
        Err(Error::Resource(ResourceLimit::QueryPairs))
    );
    let declaration = format!(">=1.0.0{}<2.0.0", " ".repeat(23_000));
    // Valid source content; percent encoding, not schema validity, exceeds the limit.
    hydragen::compatibility::Requirement::parse(&declaration).unwrap();
    assert_eq!(
        badges::stored_text(&declaration, Style::Flat),
        Err(Error::Resource(ResourceLimit::UrlBytes))
    );
    let source =
        PublicSourceUrl::parse_shape(&format!("https://raw.example.com/{}", "%20".repeat(14_000)))
            .unwrap();
    assert_eq!(
        badges::public_dynamic(LayerManifestFormat::Yaml, &source, Style::Flat),
        Err(Error::Resource(ResourceLimit::UrlBytes))
    );
}
