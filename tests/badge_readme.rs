use hydragen::badges::{
    self, PublicSourceUrl, Style,
    readme::{self, Conflict, Error, Mode, Refresh, Resource},
};

fn image(style: Style) -> String {
    badges::stored_text("=1.0.0", style)
        .unwrap()
        .as_str()
        .into()
}

fn markdown(style: Style) -> String {
    format!(
        "[![Declared support]({})]({})",
        image(style),
        badges::DESTINATION
    )
}

fn candidate(source: &str, declaration: &str) -> String {
    match readme::refresh_stored(source, declaration).unwrap() {
        Refresh::Candidate(candidate) => candidate,
        Refresh::Unchanged => panic!("expected a real candidate"),
    }
}

/// Physical expectations are constructed independently of the recognizer. The
/// builders supply artwork/identity, not the expected source mapping.
fn physical_case(prefix: &str, raw_message: &str, suffix: &str, url_tail: &str) {
    let source = format!("{prefix}{raw_message}{url_tail}{suffix}");
    let expected = prefix.len()..prefix.len() + raw_message.len();
    let occurrences = readme::scan(&source).unwrap();
    assert_eq!(occurrences.len(), 1);
    assert_eq!(occurrences[0].message_span, Some(expected.clone()));
    assert_eq!(&source[expected.clone()], raw_message);
    let updated = candidate(&source, "=2.0.0-Rc.1+build.7");
    let replacement = "%3D2.0.0-Rc.1%2Bbuild.7";
    assert_eq!(
        updated,
        format!(
            "{}{replacement}{}",
            &source[..expected.start],
            &source[expected.end..]
        )
    );
    readme::check_stored(&updated, "=2.0.0-Rc.1+build.7").unwrap();
    assert_eq!(
        readme::refresh_stored(&updated, "=2.0.0-Rc.1+build.7").unwrap(),
        Refresh::Unchanged
    );
}

#[test]
fn inline_markdown_every_style_preserves_source_and_semantics() {
    for style in Style::ALL {
        let source = format!(
            "# Prøject\r\n\r\n{}\r\n\r\nUnrelated λ bytes.\r\n",
            markdown(style)
        );
        let before = readme::scan(&source).unwrap().remove(0);
        assert_eq!(before.style, style);
        assert_eq!(before.mode, Mode::StoredText);
        assert_eq!(before.declaration.as_deref(), Some("=1.0.0"));
        assert_eq!(before.destination.as_str(), badges::DESTINATION);
        assert_eq!(
            readme::refresh_stored(&source, "=1.0.0").unwrap(),
            Refresh::Unchanged
        );
        readme::check_stored(&source, "=1.0.0").unwrap();
        assert!(matches!(
            readme::check_stored(&source, "=2.0.0"),
            Err(Error::Mismatch { .. })
        ));
        let updated = candidate(&source, ">=1.4.2   <2.0.0");
        assert_eq!(
            updated.matches("\r\n").count(),
            source.matches("\r\n").count()
        );
        assert!(updated.ends_with("\r\n\r\nUnrelated λ bytes.\r\n"));
        let after = readme::scan(&updated).unwrap().remove(0);
        assert_eq!(before.style, after.style);
        assert_eq!(after.declaration.as_deref(), Some(">=1.4.2   <2.0.0"));
    }
}

#[test]
fn inline_angles_titles_newlines_entities_and_backslash_escapes_map_exactly() {
    let url = image(Style::Flat);
    let (_, tail) = url.split_once("message=%3D1.0.0").unwrap();
    for (opening, message, ending, tail) in [
        (
            "[![support](",
            "%3D1.0.0",
            format!(" \"Unicode λ title\")]({})", badges::DESTINATION),
            tail.to_string(),
        ),
        (
            "[![support](<",
            "%3D1.0.0",
            format!(">\n 'title')](<{}> \"repo\")", badges::DESTINATION),
            tail.to_string(),
        ),
        (
            "[![support](",
            "\\%3D1.0.0",
            format!(")]({})", badges::DESTINATION),
            tail.replace('&', "\\&"),
        ),
        (
            "[![support](",
            "&#37;3D1.0.0",
            format!(")]({})", badges::DESTINATION),
            tail.replace('&', "&amp;"),
        ),
    ] {
        let prefix = format!("Unicode π\r\n\r\n{opening}https://img.shields.io/static/v1?message=");
        physical_case(&prefix, message, &ending, &tail);
    }
}

#[test]
fn escaped_parentheses_in_an_inline_destination_are_preserved() {
    let source = format!(
        "[![support]({}&note=keep\\(these\\) \"title\")]({})",
        image(Style::Flat),
        badges::DESTINATION
    );
    readme::check_stored(&source, "=1.0.0").unwrap();
    let updated = candidate(&source, "=2.0.0");
    assert!(updated.contains("&note=keep\\(these\\) \"title\""));
    assert_eq!(
        updated,
        source.replace("message=%3D1.0.0", "message=%3D2.0.0")
    );
}

#[test]
fn reference_images_full_collapsed_and_shortcut_and_reference_outer_links() {
    let url = image(Style::Plastic);
    for image_use in ["![support][badge]", "![badge][]", "![badge]"] {
        let source = format!(
            "[{image_use}][home]\r\n\r\n[home]: <{}> \"Home title\"\r\n[badge]:\r\n  <{url}>\r\n  'Badge λ title'\r\n",
            badges::DESTINATION
        );
        readme::check_stored(&source, "=1.0.0").unwrap();
        let updated = candidate(&source, "=2.0.0");
        assert!(updated.contains("'Badge λ title'\r\n"));
        assert!(updated.contains("\"Home title\"\r\n"));
        assert!(updated.starts_with(&format!("[{image_use}][home]\r\n")));
        readme::check_stored(&updated, "=2.0.0").unwrap();
    }
}

#[test]
fn reference_definition_message_span_points_to_definition_not_use() {
    let url = image(Style::FlatSquare);
    let (_, tail) = url.split_once("message=%3D1.0.0").unwrap();
    let prefix = format!(
        "α\r\n\r\n[![support][Badge]]({})\r\n\r\n[badge]: <https://img.shields.io/static/v1?message=",
        badges::DESTINATION
    );
    physical_case(&prefix, "%3D1.0.0", ">\r\n 'λ title'\r\n", tail);
}

#[test]
fn definitions_before_use_and_unrelated_duplicate_definitions_are_safe() {
    let source = format!(
        "[badge]: {} \"λ title\"\n[other]: https://example.com/one\n[OTHER]: https://example.com/two\n\n[![support][badge]]({})\n",
        image(Style::Flat),
        badges::DESTINATION
    );
    readme::check_stored(&source, "=1.0.0").unwrap();
    let updated = candidate(&source, "=2.0.0");
    assert_eq!(
        updated,
        source.replace("message=%3D1.0.0", "message=%3D2.0.0")
    );
    readme::check_stored(&updated, "=2.0.0").unwrap();
}

#[test]
fn shared_image_definition_cannot_change_an_unrelated_link_or_image() {
    for unrelated in ["[unrelated][badge]", "![unrelated][badge]"] {
        let source = format!(
            "[![support][badge]]({})\n\n{unrelated}\n\n[badge]: {}\n",
            badges::DESTINATION,
            image(Style::Flat)
        );
        assert_eq!(
            readme::scan(&source),
            Err(Error::Conflict(Conflict::SharedReference))
        );
        assert_eq!(
            readme::refresh_stored(&source, "=2.0.0"),
            Err(Error::Conflict(Conflict::SharedReference))
        );
    }
}

#[test]
fn reference_link_inside_an_image_description_makes_the_badge_definition_shared() {
    let source = format!(
        "[![support][badge]]({})\n\n![[unrelated][BADGE]](https://example.com/icon.png)\n\n[badge]: {}\n",
        badges::DESTINATION,
        image(Style::Flat)
    );
    // Prove that the reproduction exercises a resolved reference link inside
    // another image, rather than an unparsed string that merely resembles one.
    let mut image_depth = 0usize;
    let mut nested_reference_links = 0;
    for event in pulldown_cmark::Parser::new(&source) {
        match event {
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::Image { .. }) => {
                image_depth += 1;
            }
            pulldown_cmark::Event::End(pulldown_cmark::TagEnd::Image) => {
                image_depth -= 1;
            }
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::Link {
                link_type: pulldown_cmark::LinkType::Reference,
                ..
            }) if image_depth > 0 => {
                nested_reference_links += 1;
            }
            _ => {}
        }
    }
    assert_eq!(nested_reference_links, 1);
    assert_eq!(
        readme::scan(&source),
        Err(Error::Conflict(Conflict::SharedReference))
    );
    assert_eq!(
        readme::check_stored(&source, "=1.0.0"),
        Err(Error::Conflict(Conflict::SharedReference))
    );
    assert_eq!(
        readme::refresh_stored(&source, "=2.0.0"),
        Err(Error::Conflict(Conflict::SharedReference))
    );
}

#[test]
fn reference_links_in_image_descriptions_do_not_create_badge_link_context() {
    let source = format!(
        "{}\n\n![[documentation][home]](https://example.com/icon.png)\n\n[home]: {}\n",
        markdown(Style::Flat),
        badges::DESTINATION
    );
    assert_eq!(readme::scan(&source).unwrap().len(), 1);
    readme::check_stored(&source, "=1.0.0").unwrap();
    assert_eq!(
        candidate(&source, "=2.0.0"),
        source.replace("message=%3D1.0.0", "message=%3D2.0.0")
    );
}

#[test]
fn image_description_reference_expansion_cannot_hide_a_later_support_badge() {
    let large_prefix = "https://example.com/";
    let large_url = format!("{large_prefix}{}", "x".repeat(60_000 - large_prefix.len()));
    let badge_url = image(Style::Flat);
    let source = format!(
        "{}\n\n![[first][large] [second][large]](https://example.com/icon.png)\n\n[![later support][badge]]({})\n\n[large]: {large_url}\n[badge]: {badge_url}\n",
        markdown(Style::Flat),
        badges::DESTINATION
    );
    assert_eq!(large_url.len(), 60_000);
    assert!(large_url.len() < badges::MAX_URL_BYTES);
    assert!(source.len() < 100_000);
    assert!(source.len() < readme::MAX_SOURCE_BYTES);

    // Verify the actual parser boundary: two resolved links in the ordinary
    // image description consume its 100,000-byte expansion allowance. It then
    // silently omits the later reference image, despite the definition existing.
    let mut image_depth = 0usize;
    let mut nested_reference_links = 0;
    let mut nested_expansion_bytes = 0;
    let mut inline_support_images = 0;
    let mut later_reference_images = 0;
    for event in pulldown_cmark::Parser::new(&source) {
        match event {
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::Image {
                link_type,
                dest_url,
                ..
            }) => {
                image_depth += 1;
                if dest_url.as_ref() == badge_url.as_str() {
                    match link_type {
                        pulldown_cmark::LinkType::Inline => inline_support_images += 1,
                        pulldown_cmark::LinkType::Reference => later_reference_images += 1,
                        _ => {}
                    }
                }
            }
            pulldown_cmark::Event::End(pulldown_cmark::TagEnd::Image) => {
                image_depth -= 1;
            }
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::Link {
                link_type: pulldown_cmark::LinkType::Reference,
                dest_url,
                title,
                ..
            }) if image_depth > 0 => {
                nested_reference_links += 1;
                nested_expansion_bytes += dest_url.len() + title.len();
            }
            _ => {}
        }
    }
    assert_eq!(inline_support_images, 1);
    assert_eq!(nested_reference_links, 2);
    assert_eq!(nested_expansion_bytes, 120_000);
    assert_eq!(later_reference_images, 0);
    assert_eq!(
        readme::scan(&source),
        Err(Error::Resource(Resource::ReferenceExpansion))
    );
    assert_eq!(
        readme::check_stored(&source, "=1.0.0"),
        Err(Error::Resource(Resource::ReferenceExpansion))
    );
    assert_eq!(
        readme::refresh_stored(&source, "=2.0.0"),
        Err(Error::Resource(Resource::ReferenceExpansion))
    );
}

#[test]
fn duplicate_reference_definitions_and_case_folded_duplicates_refuse() {
    for second_label in ["badge", "BADGE"] {
        let source = format!(
            "[![support][badge]]({})\n\n[badge]: {}\n[{second_label}]: https://example.com/other\n",
            badges::DESTINATION,
            image(Style::Flat)
        );
        assert_eq!(
            readme::scan(&source),
            Err(Error::Conflict(Conflict::DuplicateReference))
        );
    }
    let source = format!(
        "[![support]({})][home]\n\n[home]: {}\n[HOME]: https://example.com/other\n",
        image(Style::Flat),
        badges::DESTINATION
    );
    assert_eq!(
        readme::scan(&source),
        Err(Error::Conflict(Conflict::DuplicateReference))
    );
}

#[test]
fn linked_html_supports_quotes_unquoted_values_and_entity_delimiters() {
    for quote in ["\"", "'", ""] {
        for separator in ["&amp;", "&#38;", "&#x26;"] {
            let url = image(Style::Social).replace('&', separator);
            let source = format!(
                "<p align=\"center\"><a title='λ' href={quote}{}{quote}><img alt=\"support\" src={quote}{url}{quote} height=22></a></p>\r\n",
                badges::DESTINATION
            );
            let occurrences = readme::scan(&source).unwrap();
            assert_eq!(occurrences.len(), 1);
            assert_eq!(occurrences[0].style, Style::Social);
            let updated = candidate(&source, "=2.0.0");
            assert_eq!(
                updated,
                source.replace("message=%3D1.0.0", "message=%3D2.0.0")
            );
            readme::check_stored(&updated, "=2.0.0").unwrap();
        }
    }
}

#[test]
fn html_attribute_value_spans_exclude_attribute_names_and_quotes() {
    let url = image(Style::Flat);
    let (_, tail) = url.split_once("message=%3D1.0.0").unwrap();
    for quote in ["\"", "'", ""] {
        for raw_message in [
            "&#37;3D1.0.0",
            "&#00000000000000000000000000000000000037;3D1.0.0",
        ] {
            let prefix = format!(
                "π\r\n\r\n<a href=\"{}\">\r\n<img title=\"λ\" src={quote}https://img.shields.io/static/v1?message=",
                badges::DESTINATION
            );
            physical_case(
                &prefix,
                raw_message,
                &format!("{quote} alt='x'></a>\r\n"),
                &tail.replace('&', "&#x26;"),
            );
        }
    }
}

#[test]
fn mixed_markdown_html_context_survives_separate_parser_events() {
    let url = image(Style::Flat);
    for source in [
        format!("<a href=\"{}\">![support]({url})</a>", badges::DESTINATION),
        format!(
            "<a href=\"{}\">\n\n![support]({url})\n\n</a>\n",
            badges::DESTINATION
        ),
        format!(
            "[<img alt='support' src=\"{url}\">]({})",
            badges::DESTINATION
        ),
        format!(
            "prefix <span><a href=\"{}\">![support]({url})</a></span> suffix",
            badges::DESTINATION
        ),
    ] {
        readme::check_stored(&source, "=1.0.0").unwrap();
        readme::check_stored(&candidate(&source, "=2.0.0"), "=2.0.0").unwrap();
    }
}

#[test]
fn front_matter_code_comments_and_raw_text_do_not_supply_targets() {
    let badge = markdown(Style::Flat);
    let html = format!(
        "<a href=\"{}\"><img src=\"{}\"></a>",
        badges::DESTINATION,
        image(Style::Flat)
    );
    for source in [
        format!("---\nexample: {badge}\n---\n\n# Title\n"),
        format!("+++\nexample = '{badge}'\n+++\n\n# Title\n"),
        format!("```markdown\n{badge}\n{html}\n```\n"),
        format!("    {badge}\n"),
        format!("`{badge}` and `{html}`"),
        format!("<!--\n{badge}\n{html}\n-->\n"),
        format!("<script>const text = '{html}';\n{badge}\n</script>\n"),
        format!("<style>/* {html}\n{badge} */</style>\n"),
        format!("<pre>{html}</pre>"),
        format!("<code>{html}</code>"),
    ] {
        assert!(readme::scan(&source).unwrap().is_empty(), "{source}");
        assert_eq!(readme::check_stored(&source, "=1.0.0"), Err(Error::Missing));
    }
}

#[test]
fn ignored_examples_can_coexist_with_one_real_badge() {
    let badge = markdown(Style::Flat);
    let source = format!("```md\n{badge}\n```\n\n<!-- {badge} -->\n\n{badge}\n");
    assert_eq!(readme::scan(&source).unwrap().len(), 1);
    let updated = candidate(&source, "=2.0.0");
    assert_eq!(updated.matches("message=%3D1.0.0").count(), 2);
    assert_eq!(updated.matches("message=%3D2.0.0").count(), 1);
}

#[test]
fn dynamic_modes_report_source_and_never_silently_refresh_stored_text() {
    let source_url = PublicSourceUrl::parse_shape(
        "https://raw.githubusercontent.com/example/project/ref/layer.toml",
    )
    .unwrap();
    for format in [
        hydragen::LayerManifestFormat::Yaml,
        hydragen::LayerManifestFormat::Toml,
        hydragen::LayerManifestFormat::Json,
    ] {
        let image = badges::public_dynamic(format, &source_url, Style::Plastic).unwrap();
        let source = format!("[![support]({})]({})", image.as_str(), badges::DESTINATION);
        let occurrence = readme::scan(&source).unwrap().remove(0);
        assert!(matches!(occurrence.mode, Mode::Dynamic { .. }));
        assert_eq!(occurrence.declaration, None);
        assert_eq!(occurrence.message_span, None);
        assert_eq!(
            readme::check_stored(&source, "=1.0.0"),
            Err(Error::DynamicOnly)
        );
        assert_eq!(
            readme::refresh_stored(&source, "=2.0.0"),
            Err(Error::DynamicOnly)
        );
    }
}

#[test]
fn multiple_targets_and_conflicting_static_source_parameters_refuse() {
    let badge = markdown(Style::Flat);
    assert_eq!(
        readme::refresh_stored(&format!("{badge}\n\n{badge}"), "=2.0.0"),
        Err(Error::Ambiguous { count: 2 })
    );
    let source = format!(
        "[![support]({}&url=https%3A%2F%2Fexample.com%2Flayer.json)]({})",
        image(Style::Flat),
        badges::DESTINATION
    );
    assert_eq!(
        readme::scan(&source),
        Err(Error::Conflict(Conflict::Identity))
    );
}

#[test]
fn duplicate_attributes_malformed_nesting_and_foreign_content_refuse() {
    for source in [
        format!(
            "<a href=\"{}\"><img src=\"{}\" SRC=\"{}\"></a>",
            badges::DESTINATION,
            image(Style::Flat),
            image(Style::Flat)
        ),
        format!(
            "<a href=\"{}\" href=\"{}\"><img src=\"{}\"></a>",
            badges::DESTINATION,
            badges::DESTINATION,
            image(Style::Flat)
        ),
        format!(
            "<div><a href=\"{}\"><img src=\"{}\"></div></a>",
            badges::DESTINATION,
            image(Style::Flat)
        ),
        format!(
            "<a href=\"{}\"><img src=\"{}\">",
            badges::DESTINATION,
            image(Style::Flat)
        ),
        "<svg><a href=\"https://example.com\"></a></svg>".into(),
        "<div/>".into(),
        "<p><div>implicitly closes the paragraph</div></p>".into(),
        "<table><a href=\"https://example.com\"><tr><td>x</td></tr></a></table>".into(),
    ] {
        assert!(matches!(readme::scan(&source), Err(Error::Conflict(_))));
        assert!(readme::refresh_stored(&source, "=2.0.0").is_err());
    }
}

#[test]
fn alternate_html_image_sources_cannot_satisfy_the_exact_image_identity() {
    let source = format!(
        "<a href=\"{}\"><img src=\"{}\" srcset=\"https://example.com/other.svg 2x\"></a>",
        badges::DESTINATION,
        image(Style::Flat)
    );
    assert_eq!(
        readme::scan(&source),
        Err(Error::Conflict(Conflict::Identity))
    );
}

#[test]
fn incorrect_identity_does_not_masquerade_as_a_matching_badge() {
    let correct = markdown(Style::Flat);
    let wrong_link = correct.replace(badges::DESTINATION, "https://example.com/not-hydragen");
    assert_eq!(
        readme::check_stored(&wrong_link, "=1.0.0"),
        Err(Error::Missing)
    );
    let wrong_logo = correct.replace("logo=data", "logo=not-data");
    assert_eq!(
        readme::scan(&wrong_logo),
        Err(Error::Conflict(Conflict::Identity))
    );
    // Refresh recognizes identity, not a licence to restyle existing artwork.
    // Other presentation parameters are left byte-for-byte as the author wrote them.
    let other_color = correct.replace("labelColor=20262e", "labelColor=20262E");
    let updated = candidate(&other_color, "=2.0.0");
    assert!(updated.contains("labelColor=20262E"));
    let local_image = format!("[![Hydragen](docs/icon.svg)]({})", badges::DESTINATION);
    assert!(readme::scan(&local_image).unwrap().is_empty());
}

#[test]
fn query_order_other_parameters_and_noncanonical_message_spelling_are_preserved() {
    let url = image(Style::ForTheBadge);
    let (_, tail) = url.split_once("?message=%3D1.0.0&").unwrap();
    let url =
        format!("https://img.shields.io/static/v1?cacheSeconds=3600&{tail}&%6dessage=%3d1.0.0");
    let source = format!("[![support]({url})]({})", badges::DESTINATION);
    readme::check_stored(&source, "=1.0.0").unwrap();
    let updated = candidate(&source, "=2.0.0");
    assert_eq!(
        updated,
        source.replace("%6dessage=%3d1.0.0", "%6dessage=%3D2.0.0")
    );
}

#[test]
fn resource_refusals_are_distinct_from_invalid_declarations() {
    assert_eq!(
        readme::scan(&"x".repeat(readme::MAX_SOURCE_BYTES + 1)),
        Err(Error::Resource(Resource::SourceBytes))
    );
    let deep = format!("{}{}", "<span>".repeat(65), "</span>".repeat(65));
    assert_eq!(
        readme::scan(&deep),
        Err(Error::Resource(Resource::HtmlDepth))
    );
    let tokens = "*x* ".repeat(35_000);
    assert_eq!(
        readme::scan(&tokens),
        Err(Error::Resource(Resource::Tokens))
    );
    assert!(matches!(
        readme::check_stored(&markdown(Style::Flat), "^1.0.0"),
        Err(Error::Badge(badges::Error::Content(_)))
    ));
    let url = format!("{}&message=%3D2.0.0", image(Style::Flat));
    let source = format!("[![support]({url})]({})", badges::DESTINATION);
    assert!(matches!(
        readme::scan(&source),
        Err(Error::Badge(badges::Error::Delivery(
            badges::DeliveryError::DuplicateQueryKey(_)
        )))
    ));
    let url = format!("{}{}", image(Style::Flat), "&x=value".repeat(33));
    let source = format!("[![support]({url})]({})", badges::DESTINATION);
    assert_eq!(
        readme::scan(&source),
        Err(Error::Badge(badges::Error::Resource(
            badges::ResourceLimit::QueryPairs
        )))
    );
    let url = format!(
        "https://img.shields.io/static/v1?x={}",
        "x".repeat(badges::MAX_URL_BYTES)
    );
    let source = format!("[![support]({url})]({})", badges::DESTINATION);
    assert_eq!(
        readme::scan(&source),
        Err(Error::Badge(badges::Error::Resource(
            badges::ResourceLimit::UrlBytes
        )))
    );
    let base = markdown(Style::Flat);
    let source = format!(
        "{base}\n\n{}",
        "x".repeat(readme::MAX_SOURCE_BYTES - base.len() - 2)
    );
    assert_eq!(
        readme::refresh_stored(&source, "=2.0.0-Rc.1+build.7"),
        Err(Error::Resource(Resource::SourceBytes))
    );
}

#[test]
fn unsupported_entity_mapping_refuses_instead_of_guessing_a_physical_offset() {
    // Semicolonless HTML references are outside this explicitly mapped subset.
    // A numeric reference still decodes in the real parser but cannot be edited
    // using an assumed raw/decoded offset.
    let url = image(Style::Flat).replace("message=%3D", "message=&#37%33D");
    let source = format!(
        "<a href=\"{}\"><img src=\"{url}\"></a>",
        badges::DESTINATION
    );
    assert!(readme::scan(&source).is_err());
}

#[test]
fn diagnostic_display_is_human_readable_and_escapes_untrusted_payloads() {
    let error = Error::Mismatch {
        expected: "=2.0.0".into(),
        actual: "\u{1b}[31munsafe\n".into(),
    };
    let display = error.to_string();
    assert!(!display.contains('\u{1b}'));
    assert!(!display.contains('\n'));
    assert!(display.contains("refresh"));
    assert!(
        !Error::Conflict(Conflict::SharedReference)
            .to_string()
            .contains("SharedReference")
    );
}
