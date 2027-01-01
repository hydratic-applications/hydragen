use hydragen::{
    LayerManifestFormat,
    badges::{
        self, PublicSourceUrl, Style,
        placement::{self, EditKind, Error, ManualReason, Plan, ReadmeInput, Request},
        readme::{self, Mode},
    },
};

fn stored(declaration: &str) -> Request<'_> {
    Request {
        declaration,
        mode: Mode::StoredText,
    }
}

fn dynamic(source: &str, format: LayerManifestFormat) -> Request<'static> {
    Request {
        declaration: "=1.0.0",
        mode: Mode::Dynamic {
            format,
            source: PublicSourceUrl::parse_shape(source).unwrap(),
        },
    }
}

fn other(style: Style, label: &str) -> String {
    format!(
        "[![{label}](https://img.shields.io/badge/{label}-ok-green?style={})](https://example.com/{label})",
        style.as_str()
    )
}

fn support(style: Style, declaration: &str) -> String {
    format!(
        "[![support]({})]({})",
        badges::stored_text(declaration, style).unwrap().as_str(),
        badges::DESTINATION
    )
}

fn insertion(source: &str, request: &Request<'_>) -> placement::Edit {
    let plan = placement::plan(ReadmeInput::Existing(source), request).unwrap();
    let Plan::Edit(edit) = plan else {
        panic!("expected an insertion plan, got {plan:?}");
    };
    assert_eq!(edit.kind, EditKind::Insert);
    assert_eq!(edit.range.start, edit.range.end);
    assert_eq!(
        edit.candidate,
        format!(
            "{}{}{}",
            &source[..edit.range.start],
            edit.replacement,
            &source[edit.range.end..]
        )
    );
    assert_eq!(readme::scan(&edit.candidate).unwrap().len(), 1);
    if matches!(request.mode, Mode::StoredText) {
        readme::check_stored(&edit.candidate, request.declaration).unwrap();
    }
    edit
}

#[test]
fn missing_creates_one_literal_title_but_existing_empty_does_not() {
    let request = stored("=1.0.0");
    let Plan::Create {
        candidate,
        snippet,
        style,
    } = placement::plan(
        ReadmeInput::Missing {
            title: Some("Project"),
            layer_name: "accepted-layer",
        },
        &request,
    )
    .unwrap()
    else {
        panic!("expected creation");
    };
    assert_eq!(candidate, format!("# Project\n\n{}\n", snippet.markdown));
    assert_eq!(style, Style::Flat);
    let edit = insertion("", &request);
    assert_eq!(edit.candidate, format!("{}\n", edit.snippet.markdown));
    assert!(!edit.candidate.starts_with('#'));
}

#[test]
fn fallback_title_is_schema_validated_and_literal() {
    let request = stored("=1.0.0");
    let Plan::Create { candidate, .. } = placement::plan(
        ReadmeInput::Missing {
            title: None,
            layer_name: "@scope/layer",
        },
        &request,
    )
    .unwrap() else {
        panic!("expected creation");
    };
    assert!(candidate.starts_with("# \\@scope\\/layer\n\n"));
    assert!(matches!(
        placement::plan(
            ReadmeInput::Missing {
                title: None,
                layer_name: "UPPER"
            },
            &request
        ),
        Err(Error::Badge(badges::Error::Content(_)))
    ));
}

#[test]
fn title_punctuation_entities_and_html_are_rendered_as_literal_text() {
    let title = " [name](https://evil.example) # <img src=x> &amp; `code` \\ ";
    let Plan::Create { candidate, .. } = placement::plan(
        ReadmeInput::Missing {
            title: Some(title),
            layer_name: "layer",
        },
        &stored("=1.0.0"),
    )
    .unwrap() else {
        panic!("expected creation");
    };
    let mut heading = false;
    let mut text = String::new();
    let mut headings = 0;
    for event in pulldown_cmark::Parser::new(&candidate) {
        match event {
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::Heading { .. }) => {
                heading = true;
                headings += 1;
            }
            pulldown_cmark::Event::End(pulldown_cmark::TagEnd::Heading(_)) => heading = false,
            pulldown_cmark::Event::Text(value) if heading => text.push_str(&value),
            pulldown_cmark::Event::Html(_) | pulldown_cmark::Event::InlineHtml(_) => {
                panic!("title created HTML")
            }
            _ => {}
        }
    }
    assert_eq!(headings, 1);
    assert_eq!(text, title);
}

#[test]
fn title_control_newline_and_blank_injection_is_rejected() {
    for title in [
        "",
        "   ",
        "a\n# injected",
        "a\rtitle",
        "a\0b",
        "a\u{1b}b",
        "a\u{2028}b",
        "a\u{2029}b",
    ] {
        assert_eq!(
            placement::plan(
                ReadmeInput::Missing {
                    title: Some(title),
                    layer_name: "valid"
                },
                &stored("=1.0.0")
            ),
            Err(Error::InvalidTitle)
        );
    }
}

#[test]
fn atx_and_setext_titles_use_complete_structural_boundaries() {
    for source in [
        "# Title\nProse follows.\n",
        "Title\n=====\nProse follows.\n",
        "# Title",
        "Title\n=====",
    ] {
        let edit = insertion(source, &stored(">=1.4.2   <2.0.0"));
        let title_end = source.find("Prose").unwrap_or(source.len());
        assert_eq!(edit.range.start, title_end);
        assert!(edit.candidate.starts_with(&source[..title_end]));
        assert!(edit.candidate.contains("\n\n[![Declared Hydragen support]"));
    }
}

#[test]
fn a_later_heading_is_not_misidentified_as_the_opening_title() {
    let source = "Opening prose.\n\n# Later heading\n\nLater body.\n";
    let edit = insertion(source, &stored("=1.0.0"));
    assert_eq!(edit.range, 0..0);
    assert_eq!(&edit.candidate[edit.replacement.len()..], source);
}

#[test]
fn setext_h2_pair_is_never_split_by_fallback_insertion() {
    let source = "Existing subtitle\n-----------------\n\nBody\n";
    let edit = insertion(source, &stored("=1.0.0"));
    assert_eq!(edit.range, 0..0);
    assert!(edit.candidate.ends_with(source));
}

#[test]
fn yaml_and_plus_front_matter_comments_and_reference_adjacencies_are_preserved() {
    for delimiter in ["---", "+++"] {
        let source = format!(
            "{delimiter}\ntitle: metadata\n{delimiter}\n<!-- keep this -->\n[unused]: https://example.com/path \"title\"\n\nBody.\n"
        );
        let edit = insertion(&source, &stored("=1.0.0"));
        assert_eq!(edit.range.start, source.find("\n[unused]").unwrap());
        assert!(
            edit.candidate
                .contains("[unused]: https://example.com/path \"title\"\n\nBody.")
        );
        assert_eq!(edit.candidate.matches("<!-- keep this -->").count(), 1);
    }
}

#[test]
fn only_reference_definitions_without_visible_content_get_a_safe_use_site() {
    let source = "[status]: https://example.com/status.svg \"unused title\"\n";
    let edit = insertion(source, &stored("=1.0.0"));
    assert_eq!(edit.range, 0..0);
    assert!(edit.candidate.ends_with(source));
}

#[test]
fn setext_title_and_adjacent_definition_are_never_split_or_reinterpreted() {
    let source =
        "Title\n=====\n[remote]: https://example.com/remote.svg \"remote title\"\n\nBody.\n";
    let edit = insertion(source, &stored("=1.0.0"));
    assert_eq!(edit.range.start, source.find("[remote]:").unwrap());
    assert!(edit.candidate.starts_with("Title\n=====\n"));
    assert!(
        edit.candidate
            .ends_with("[remote]: https://example.com/remote.svg \"remote title\"\n\nBody.\n")
    );
}

#[test]
fn mixed_markdown_html_image_groups_keep_their_native_use_sites() {
    for source in [
        "# Title\n\n[<img src=\"https://img.shields.io/badge/status-ok-green?style=plastic\">](https://example.com)\n",
        "# Title\n\n<a href=\"https://example.com\">![status](https://img.shields.io/badge/status-ok-green?style=plastic)</a>\n",
        "# Title\n\n<p align=\"center\">\n\n[![status](https://img.shields.io/badge/status-ok-green?style=plastic)](https://example.com)\n\n</p>\n",
    ] {
        let edit = insertion(source, &stored("=1.0.0"));
        assert_eq!(edit.style, Style::Plastic);
        assert_eq!(
            &edit.candidate[..edit.range.start],
            &source[..edit.range.start]
        );
    }
}

#[test]
fn blank_existing_sources_and_empty_alignment_containers_do_not_invent_titles() {
    for source in [
        " \t\n",
        "<div align=\"center\"></div>\n",
        "<p align=\"center\"></p>\n",
    ] {
        let edit = insertion(source, &stored("=1.0.0"));
        assert!(!edit.candidate.contains("# "));
        if source.starts_with("<div") {
            assert!(edit.candidate.starts_with("<div align=\"center\">\n<p><a "));
            assert!(edit.candidate.ends_with("</p></div>\n"));
        }
    }
}

#[test]
fn inline_groups_infer_each_native_style_without_copying_other_branding() {
    for style in Style::ALL {
        let row = format!("{} {}", other(style, "build"), other(style, "coverage"));
        let source = format!("# Title\n\n{row}\n\nOrdinary prose.\n");
        let edit = insertion(&source, &stored("=2.0.0-rc.1+build.7"));
        assert_eq!(edit.style, style);
        assert_eq!(edit.range.start, source.find("\n\nOrdinary").unwrap());
        assert_eq!(edit.replacement, format!(" {}", edit.snippet.markdown));
        let badge = readme::scan(&edit.candidate).unwrap().remove(0);
        assert_eq!(badge.style, style);
        assert_eq!(badge.declaration.as_deref(), Some("=2.0.0-rc.1+build.7"));
        assert_eq!(
            badge
                .image_url
                .query_pairs()
                .find(|(key, _)| key == "color")
                .unwrap()
                .1,
            "20262e"
        );
        assert_eq!(
            badge
                .image_url
                .query_pairs()
                .find(|(key, _)| key == "labelColor")
                .unwrap()
                .1,
            "20262e"
        );
    }
}

#[test]
fn title_shields_and_later_badges_do_not_supply_intro_style() {
    let source = format!(
        "# [![wordmark](https://img.shields.io/badge/title-ok-blue?style=plastic)](https://example.com)\n\nProse stops the intro.\n\n{}\n",
        other(Style::Social, "later")
    );
    let edit = insertion(&source, &stored("=1.0.0"));
    assert_eq!(edit.style, Style::Flat);
    assert!(edit.range.start < source.find("Prose").unwrap() + 1);
}

#[test]
fn mixed_or_unknown_styles_fall_back_to_flat() {
    for row in [
        format!(
            "{} {}",
            other(Style::Plastic, "one"),
            other(Style::Social, "two")
        ),
        format!(
            "{} [![other](https://img.shields.io/badge/other-ok-green?style=unknown)](https://example.com)",
            other(Style::Social, "one")
        ),
        "[![wordmark](https://example.com/image.svg)](https://example.com)".into(),
    ] {
        let edit = insertion(&format!("# Title\n\n{row}\n"), &stored("=1.0.0"));
        assert_eq!(edit.style, Style::Flat);
    }
}

#[test]
fn reference_badge_groups_insert_at_the_physical_use_not_remote_definition() {
    let source = "# Title\n\n[![build][image]][home]\n\nProse.\n\n[image]: https://img.shields.io/badge/build-ok-green?style=plastic \"kept title\"\n[home]: https://example.com/home\n";
    let edit = insertion(source, &stored("=1.0.0"));
    assert_eq!(edit.style, Style::Plastic);
    assert_eq!(edit.range.start, source.find("\n\nProse").unwrap());
    assert!(edit.range.start < source.find("[image]:").unwrap());
    assert!(
        edit.candidate
            .ends_with("[home]: https://example.com/home\n")
    );
}

#[test]
fn multiline_and_two_paragraph_badge_rows_keep_existing_line_breaks() {
    for separator in ["\n", "  \n", "\n\n"] {
        let source = format!(
            "# Title\n\n{}{separator}{}\n\nProse.\n",
            other(Style::Plastic, "one"),
            other(Style::Plastic, "two")
        );
        let edit = insertion(&source, &stored("=1.0.0"));
        assert_eq!(edit.style, Style::Plastic);
        assert!(edit.replacement.starts_with('\n') || edit.replacement.starts_with("  \n"));
        assert!(edit.candidate.starts_with(&source[..edit.range.start]));
    }
}

#[test]
fn centered_html_header_linked_wordmark_and_two_rows_keep_alignment() {
    let source = "<div align=\"center\">\n<h1><a href=\"https://example.com\"><img src=\"https://example.com/wordmark.svg\" alt=\"Wordmark\"></a></h1>\n<p align=\"center\">\n  <a href=\"https://example.com/one\"><img src=\"https://img.shields.io/badge/one-ok-green?style=plastic\"></a>\n</p>\n<p align=\"center\">\n  <a href=\"https://example.com/two\"><img src=\"https://img.shields.io/badge/two-ok-green?style=plastic\"></a>\n</p>\n</div>\n\nBody.\n";
    let edit = insertion(source, &stored("=1.0.0"));
    assert_eq!(edit.style, Style::Plastic);
    assert!(edit.replacement.starts_with("\n  <a "));
    assert_eq!(edit.candidate.matches("<p align=\"center\">").count(), 2);
    assert_eq!(edit.candidate.matches("<div align=\"center\">").count(), 1);
    assert_eq!(edit.candidate.matches("wordmark.svg").count(), 1);
    assert!(edit.candidate.ends_with("</p>\n</div>\n\nBody.\n"));
}

#[test]
fn html_br_separators_and_numeric_entity_query_delimiters_are_not_rewritten() {
    let source = "<p align='center'><a href='https://example.com/one'><img src='https://img.shields.io/badge/one-ok-green?style=social&#38;label=one'></a><br/>\n<a href='https://example.com/two'><img src='https://img.shields.io/badge/two-ok-green?style=social'></a></p>\n";
    let edit = insertion(source, &stored("=1.0.0"));
    assert_eq!(edit.style, Style::Social);
    assert!(edit.replacement.starts_with("<br/>\n<a "));
    assert!(edit.candidate.contains("style=social&#38;label=one"));
    assert!(edit.snippet.html.contains("&amp;"));
    assert!(!edit.snippet.html.contains("?message=%3D1.0.0&label="));
}

#[test]
fn html_title_without_a_group_gets_an_html_paragraph_not_literal_markdown() {
    for source in [
        "<h1>Title &amp; detail</h1>\nHTML prose.\n",
        "<div align=\"center\"><h1><a href=\"https://example.com\"><img src=\"https://example.com/logo.svg\"></a></h1></div>\n",
    ] {
        let edit = insertion(source, &stored("=1.0.0"));
        assert!(edit.replacement.starts_with("\n<p><a "));
        assert!(!edit.replacement.contains("[!["));
    }
}

#[test]
fn crlf_unicode_and_existing_blank_bytes_are_preserved() {
    let source = format!(
        "# Prøject\r\n\r\n{}\r\n\r\nλ prose.\r\n",
        other(Style::FlatSquare, "one")
    );
    let edit = insertion(&source, &stored("=1.0.0"));
    assert_eq!(edit.style, Style::FlatSquare);
    assert_eq!(
        edit.candidate.matches("\r\n").count(),
        source.matches("\r\n").count()
    );
    assert!(edit.candidate.ends_with("\r\n\r\nλ prose.\r\n"));
}

#[test]
fn mixed_line_endings_request_manual_insertion_but_not_manual_refresh() {
    let source = "# Title\r\n\nBody\n";
    assert!(matches!(
        placement::plan(ReadmeInput::Existing(source), &stored("=1.0.0")).unwrap(),
        Plan::Manual {
            reason: ManualReason::MixedLineEndings,
            ..
        }
    ));
    let source = format!("# Title\r\n\n{}\n", support(Style::Plastic, "=1.0.0"));
    let Plan::Edit(edit) =
        placement::plan(ReadmeInput::Existing(&source), &stored("=2.0.0")).unwrap()
    else {
        panic!("expected refresh");
    };
    assert_eq!(edit.kind, EditKind::Refresh);
    assert_eq!(
        edit.candidate,
        source.replace("message=%3D1.0.0", "message=%3D2.0.0")
    );
}

#[test]
fn later_existing_support_is_reconciled_globally_not_duplicated() {
    let source = format!(
        "# Title\n\nIntro prose.\n\n## Much later\n\n{}\n",
        support(Style::Social, "=1.0.0")
    );
    assert!(matches!(
        placement::plan(ReadmeInput::Existing(&source), &stored("=1.0.0")).unwrap(),
        Plan::Current {
            style: Style::Social,
            ..
        }
    ));
    let Plan::Edit(edit) =
        placement::plan(ReadmeInput::Existing(&source), &stored("=2.0.0")).unwrap()
    else {
        panic!("expected refresh");
    };
    assert_eq!(edit.kind, EditKind::Refresh);
    assert!(edit.range.start > source.find("Much later").unwrap());
    assert_eq!(
        edit.candidate,
        source.replace("message=%3D1.0.0", "message=%3D2.0.0")
    );
    assert_eq!(edit.style, Style::Social);
}

#[test]
fn equivalent_dynamic_source_encoding_and_yaml_yml_are_current() {
    let old = dynamic(
        "https://RAW.EXAMPLE.COM:443/owner/%72epo/ref%2fpart/layer.yaml",
        LayerManifestFormat::Yaml,
    );
    let url = badges::public_dynamic(
        LayerManifestFormat::Yaml,
        match &old.mode {
            Mode::Dynamic { source, .. } => source,
            _ => unreachable!(),
        },
        Style::ForTheBadge,
    )
    .unwrap();
    let source = format!(
        "# Title\n\nProse.\n\n[![support]({})]({})\n",
        url.as_str(),
        badges::DESTINATION
    );
    let request = dynamic(
        "https://raw.example.com/owner/repo/ref%2Fpart/layer.yaml",
        LayerManifestFormat::Yml,
    );
    assert!(matches!(
        placement::plan(ReadmeInput::Existing(&source), &request).unwrap(),
        Plan::Current {
            style: Style::ForTheBadge,
            ..
        }
    ));
}

#[test]
fn dynamic_creation_and_insertion_use_native_routes_and_escaped_html() {
    for format in [
        LayerManifestFormat::Yaml,
        LayerManifestFormat::Yml,
        LayerManifestFormat::Toml,
        LayerManifestFormat::Json,
    ] {
        let request = dynamic(
            "https://raw.example.com/repo/ref/layer.json?raw=true&view=source",
            format,
        );
        let edit = insertion("# Title\n", &request);
        let occurrence = readme::scan(&edit.candidate).unwrap().remove(0);
        assert!(matches!(occurrence.mode, Mode::Dynamic { .. }));
        assert!(edit.snippet.html.contains("&amp;query="));
        assert!(!edit.snippet.html.contains("message="));
    }
}

#[test]
fn wrong_mode_source_format_and_ambiguous_targets_are_errors_not_manual() {
    let request = dynamic(
        "https://raw.example.com/repo/ref/layer.json",
        LayerManifestFormat::Json,
    );
    assert_eq!(
        placement::plan(
            ReadmeInput::Existing(&support(Style::Flat, "=1.0.0")),
            &request
        ),
        Err(Error::ModeConflict)
    );
    let image = badges::public_dynamic(
        LayerManifestFormat::Json,
        match &request.mode {
            Mode::Dynamic { source, .. } => source,
            _ => unreachable!(),
        },
        Style::Flat,
    )
    .unwrap();
    let source = format!("[![support]({})]({})", image.as_str(), badges::DESTINATION);
    assert_eq!(
        placement::plan(ReadmeInput::Existing(&source), &stored("=1.0.0")),
        Err(Error::ModeConflict)
    );
    assert_eq!(
        placement::plan(
            ReadmeInput::Existing(&source),
            &dynamic(
                "https://raw.example.com/repo/different/layer.json",
                LayerManifestFormat::Json
            )
        ),
        Err(Error::SourceConflict)
    );
    assert_eq!(
        placement::plan(
            ReadmeInput::Existing(&source),
            &dynamic(
                "https://raw.example.com/repo/ref/layer.json",
                LayerManifestFormat::Toml
            )
        ),
        Err(Error::ModeConflict)
    );
    let source = format!(
        "{}\n\n{}",
        support(Style::Flat, "=1.0.0"),
        support(Style::Flat, "=1.0.0")
    );
    assert!(matches!(
        placement::plan(ReadmeInput::Existing(&source), &stored("=1.0.0")),
        Err(Error::Recognition(readme::Error::Ambiguous { count: 2 }))
    ));
}

#[test]
fn encoded_reserved_slash_does_not_become_a_different_source_path() {
    let old = dynamic(
        "https://raw.example.com/repo/ref%2Fpart/layer.json",
        LayerManifestFormat::Json,
    );
    let url = badges::public_dynamic(
        LayerManifestFormat::Json,
        match &old.mode {
            Mode::Dynamic { source, .. } => source,
            _ => unreachable!(),
        },
        Style::Flat,
    )
    .unwrap();
    let source = format!("[![support]({})]({})", url.as_str(), badges::DESTINATION);
    assert_eq!(
        placement::plan(
            ReadmeInput::Existing(&source),
            &dynamic(
                "https://raw.example.com/repo/ref/part/layer.json",
                LayerManifestFormat::Json
            )
        ),
        Err(Error::SourceConflict)
    );
}

#[test]
fn examples_comments_and_code_do_not_supply_real_targets_or_style() {
    let source = format!(
        "# Title\n\n<!-- {} -->\n\n```md\n{}\n```\n\n{}\n",
        support(Style::Social, "=1.0.0"),
        support(Style::Plastic, "=1.0.0"),
        other(Style::ForTheBadge, "later")
    );
    let edit = insertion(&source, &stored("=1.0.0"));
    assert_eq!(edit.style, Style::Flat);
    assert!(edit.range.start < source.find("```md").unwrap());
    assert_eq!(edit.candidate.matches("message=%3D1.0.0").count(), 3);
    assert_eq!(readme::scan(&edit.candidate).unwrap().len(), 1);
}

#[test]
fn unsupported_intro_or_incomplete_recognition_has_no_edit_authority() {
    for (source, reason) in [
        (
            "<span>Nested non-intro layout</span>\n",
            ManualReason::UnsupportedIntroduction,
        ),
        (
            "<table><tr><td>Uninspected</td></tr></table>",
            ManualReason::IncompleteRecognition,
        ),
        (
            "> Nested introduction.\n",
            ManualReason::UnsupportedIntroduction,
        ),
    ] {
        let Plan::Manual {
            reason: actual,
            snippet,
            ..
        } = placement::plan(ReadmeInput::Existing(source), &stored("=1.0.0")).unwrap()
        else {
            panic!("expected manual");
        };
        assert_eq!(actual, reason);
        assert!(snippet.markdown.starts_with("[!["));
    }
}

#[test]
fn malformed_content_and_resources_remain_errors_not_manual_handoffs() {
    assert!(matches!(
        placement::plan(ReadmeInput::Existing(""), &stored("^1.0.0")),
        Err(Error::Badge(badges::Error::Content(_)))
    ));
    let source = "x".repeat(readme::MAX_SOURCE_BYTES + 1);
    assert_eq!(
        placement::plan(ReadmeInput::Existing(&source), &stored("=1.0.0")),
        Err(Error::Recognition(readme::Error::Resource(
            readme::Resource::SourceBytes
        )))
    );
    let declaration = "x".repeat(placement::MAX_WORK_BYTES + 1);
    assert_eq!(
        placement::plan(ReadmeInput::Existing(""), &stored(&declaration)),
        Err(Error::Resource(placement::Resource::WorkBytes))
    );
}

fn try_plan(source: &str, request: &Request<'_>) -> Result<Plan, Error> {
    placement::plan_with_authority(
        ReadmeInput::Existing(source),
        request,
        placement::PlacementAuthority::TryAddingAnyway,
    )
}

#[test]
fn best_effort_prefix_is_fixed_flat_native_eol_and_preserves_nested_unicode_and_references() {
    for eol in ["\n", "\r\n"] {
        let source = "> Prøject **overview** and [guide][guide].\n>\n> > Nested λ.\n>\n> - First\n> - Second\n\n## Usage\n\n[guide]: https://example.com/guide \"Kept title\"\n".replace('\n', eol);
        let Plan::BestEffort(projection) = try_plan(&source, &stored("=1.0.0")).unwrap() else {
            panic!("expected fixed projection");
        };
        assert_eq!(projection.range(), 0..0);
        assert_eq!(projection.style(), Style::Flat);
        assert_eq!(projection.native_eol(), eol);
        assert_eq!(projection.reason(), ManualReason::UnsupportedIntroduction);
        assert_eq!(
            projection.policy(),
            placement::ProjectionPolicy::BeforeOpeningRootBlockquote
        );
        assert_eq!(
            projection.replacement(),
            format!("{}{eol}{eol}", projection.snippet().markdown)
        );
        assert_eq!(
            projection.candidate(),
            format!("{}{}", projection.replacement(), source)
        );
        assert_eq!(
            &projection.candidate()[projection.replacement().len()..],
            source
        );
        assert!(projection.disclosure().duplicate_risk());
        assert_eq!(projection.disclosure().snippet(), projection.snippet());
        readme::check_stored(projection.candidate(), "=1.0.0").unwrap();
        assert_eq!(readme::scan(projection.candidate()).unwrap().len(), 1);
    }
}

#[test]
fn opening_quote_projection_requires_explicit_placement_authority() {
    let source = "> Introduction.\n";
    let ordinary = placement::plan(ReadmeInput::Existing(source), &stored("=1.0.0")).unwrap();
    assert_eq!(
        placement::plan_with_authority(
            ReadmeInput::Existing(source),
            &stored("=1.0.0"),
            placement::PlacementAuthority::AutomaticOnly,
        )
        .unwrap(),
        ordinary
    );
    assert!(matches!(ordinary, Plan::Manual { .. }));
    assert!(matches!(
        try_plan(source, &stored("=1.0.0")).unwrap(),
        Plan::BestEffort(_)
    ));
}

#[test]
fn automatic_quote_offer_is_copyable_shape_evidence_not_an_insertion() {
    for source in ["> Introduction.\n", "> Introduction.\r\n"] {
        let Plan::Manual {
            reason,
            try_offer: Some(offer),
            ..
        } = placement::plan(ReadmeInput::Existing(source), &stored("=1.0.0")).unwrap()
        else {
            panic!("automatic planning must stay manual while exposing the offer");
        };
        assert_eq!(reason, ManualReason::UnsupportedIntroduction);
        assert_eq!(offer.reason(), reason);
        assert_eq!(
            offer.policy(),
            placement::ProjectionPolicy::BeforeOpeningRootBlockquote
        );
        let copied = offer;
        assert_eq!(copied, offer);
        let Plan::BestEffort(projection) = try_plan(source, &stored("=1.0.0")).unwrap() else {
            panic!("only explicit authority may build the projection");
        };
        assert_eq!(projection.reason(), offer.reason());
        assert_eq!(projection.policy(), offer.policy());
    }
}

#[test]
fn automatic_offer_excludes_fences_prefixes_incomplete_structure_and_mixed_eol() {
    for source in [
        "\n> Quote.\n",
        "<!-- comment -->\n\n> Quote.\n",
        "---\ntitle: Project\n---\n\n> Quote.\n",
        "[ref]: https://example.com\n\n> Quote.\n",
        "<div>\n\n> Quote.\n\n</div>\n",
        "<span>Unknown layout.</span>\n",
        "- Introduction.\n",
        "> Intro.\n\n```md\nunterminated",
        "> Intro.\n\n```md\nclosed\n```\n",
        "> Intro.\n>\n> ~~~md\n> closed\n> ~~~\n",
        "> Intro.\r\n\nBody\n",
        "> Intro.\n\n<!-- unterminated",
        "> Intro.\n\n<table><tr><td>Unknown</td></tr></table>\n",
    ] {
        let ordinary = placement::plan(ReadmeInput::Existing(source), &stored("=1.0.0")).unwrap();
        assert!(
            matches!(
                ordinary,
                Plan::Manual {
                    try_offer: None,
                    ..
                }
            ),
            "{source:?}: {ordinary:?}"
        );
    }
}

#[test]
fn a_real_existing_badge_is_reconciled_instead_of_offering_try() {
    let source = format!(
        "> Intro.\n\n## Later\n\n{}\n",
        support(Style::Flat, "=1.0.0")
    );
    assert!(matches!(
        placement::plan(ReadmeInput::Existing(&source), &stored("=1.0.0")).unwrap(),
        Plan::Current { .. }
    ));
    assert!(matches!(
        placement::plan(ReadmeInput::Existing(&source), &stored("=2.0.0")).unwrap(),
        Plan::Edit(_)
    ));
}

#[test]
fn try_does_not_guess_other_manual_shapes_or_split_prefix_constructs() {
    for source in [
        "\n> Quote.\n",
        "<!-- comment -->\n\n> Quote.\n",
        "---\ntitle: Project\n---\n\n> Quote.\n",
        "+++\ntitle = \"Project\"\n+++\n\n> Quote.\n",
        "[guide]: https://example.com\n\n> Quote.\n",
        "<div>\n\n> Quote.\n\n</div>\n",
        "<span>Unknown introductory layout.</span>\n",
        "- Introductory list.\n",
        "    > Indented code, not a quotation.\n",
        "> Intro.\n\n```md\nunterminated",
        "> Intro.\n>\n> ```md\n> unterminated",
        "> Intro.\n\n~~~md\nclosed example\n~~~\n",
    ] {
        let ordinary = placement::plan(ReadmeInput::Existing(source), &stored("=1.0.0"));
        assert_eq!(try_plan(source, &stored("=1.0.0")), ordinary, "{source:?}");
    }
}

#[test]
fn try_preserves_incomplete_recognition_and_mixed_eol_without_candidate() {
    for source in [
        "> Intro.\r\n\nBody\n",
        "> Intro.\rBody\r",
        "> Intro.\n\n<!-- unterminated",
        "> Intro.\n\n<div>unterminated",
        "> Intro.\n\n<table><tr><td>Uninspected</td></tr></table>\n",
    ] {
        let ordinary = placement::plan(ReadmeInput::Existing(source), &stored("=1.0.0"));
        assert_eq!(try_plan(source, &stored("=1.0.0")), ordinary);
        assert!(matches!(ordinary, Ok(Plan::Manual { .. })));
    }
}

#[test]
fn try_reconciles_later_badges_normally_instead_of_forcing_an_extra() {
    let source = format!(
        "> Intro.\n\n## Later\n\n{}\n",
        support(Style::Social, "=1.0.0")
    );
    assert!(matches!(
        try_plan(&source, &stored("=1.0.0")).unwrap(),
        Plan::Current {
            style: Style::Social,
            ..
        }
    ));
    let Plan::Edit(edit) = try_plan(&source, &stored("=2.0.0")).unwrap() else {
        panic!("expected ordinary refresh");
    };
    assert_eq!(edit.kind, EditKind::Refresh);
    assert_eq!(edit.style, Style::Social);
    assert_eq!(readme::scan(&edit.candidate).unwrap().len(), 1);
    assert!(edit.candidate.starts_with("> Intro.\n"));
    let duplicate = format!("{source}\n{}\n", support(Style::Flat, "=1.0.0"));
    assert!(matches!(
        try_plan(&duplicate, &stored("=1.0.0")),
        Err(Error::Recognition(readme::Error::Ambiguous { count: 2 }))
    ));
}

#[test]
fn try_preserves_source_and_mode_conflicts_after_unsupported_introduction() {
    let request = dynamic(
        "https://raw.example.com/repo/main/layer.yaml",
        LayerManifestFormat::Yaml,
    );
    let image = badges::public_dynamic(
        LayerManifestFormat::Yaml,
        match &request.mode {
            Mode::Dynamic { source, .. } => source,
            _ => unreachable!(),
        },
        Style::Plastic,
    )
    .unwrap();
    let source = format!(
        "> Intro.\n\n[![support]({})]({})\n",
        image.as_str(),
        badges::DESTINATION
    );
    assert!(matches!(
        try_plan(&source, &request).unwrap(),
        Plan::Current { .. }
    ));
    assert_eq!(
        try_plan(&source, &stored("=1.0.0")),
        Err(Error::ModeConflict)
    );
    assert_eq!(
        try_plan(
            &source,
            &dynamic(
                "https://raw.example.com/repo/other/layer.yaml",
                LayerManifestFormat::Yaml
            )
        ),
        Err(Error::SourceConflict)
    );
}

#[test]
fn best_effort_dynamic_candidate_uses_the_existing_serialization_and_proof() {
    let request = dynamic(
        "https://raw.example.com/repo/main/layer.yaml",
        LayerManifestFormat::Yaml,
    );
    let Plan::BestEffort(projection) = try_plan("> Intro.\n", &request).unwrap() else {
        panic!("expected projection");
    };
    let occurrences = readme::scan(projection.candidate()).unwrap();
    assert_eq!(occurrences.len(), 1);
    assert_eq!(occurrences[0].mode, request.mode);
    assert_eq!(occurrences[0].style, Style::Flat);
}

#[test]
fn try_does_not_change_ordinary_automatic_placement_or_creation() {
    for source in [
        "",
        "# Title\n",
        "Ordinary prose.\n",
        "```md\nexample\n```\n",
    ] {
        assert_eq!(
            try_plan(source, &stored("=1.0.0")),
            placement::plan(ReadmeInput::Existing(source), &stored("=1.0.0"))
        );
    }
    assert_eq!(
        placement::plan_with_authority(
            ReadmeInput::Missing {
                title: Some("Project"),
                layer_name: "layer"
            },
            &stored("=1.0.0"),
            placement::PlacementAuthority::TryAddingAnyway,
        ),
        placement::plan(
            ReadmeInput::Missing {
                title: Some("Project"),
                layer_name: "layer"
            },
            &stored("=1.0.0"),
        )
    );
}

#[test]
fn try_keeps_source_and_candidate_limits_and_invalid_delivery_as_errors() {
    let source = format!("> {}", "x".repeat(readme::MAX_SOURCE_BYTES - 2));
    assert_eq!(source.len(), readme::MAX_SOURCE_BYTES);
    assert_eq!(
        try_plan(&source, &stored("=1.0.0")),
        Err(Error::Recognition(readme::Error::Resource(
            readme::Resource::SourceBytes
        )))
    );
    assert!(matches!(
        try_plan("> Intro.\n", &stored("^1.0.0")),
        Err(Error::Badge(badges::Error::Content(_)))
    ));
    let oversized = format!("{source}x");
    assert_eq!(
        try_plan(&oversized, &stored("=1.0.0")),
        Err(Error::Recognition(readme::Error::Resource(
            readme::Resource::SourceBytes
        )))
    );
}
