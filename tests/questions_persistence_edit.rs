use std::fs;
use std::path::Path;

use hydragen::dependencies::prepare_add;
use hydragen::layer_manifest::{
    LayerManifestFormat as F, edit::append_dependencies_and_answers, parse_source,
};
use hydragen::questions::{SuppliedAnswers, prepare_questions};
use serde_json::json;

#[path = "support/insertion_oracle.rs"]
mod insertion_oracle;

#[test]
fn combined_existing_maps_preserve_fixture_owned_bytes_and_request_question_order_in_five_formats()
{
    // Each marker and insertion is authored here, never obtained from a candidate
    // or production scanner. `after` distinguishes value ends from footer starts.
    for (format, source, sites) in [
        (
            F::Json,
            r#"{"name":"app","dependencies":["../old"],"answers":{"@team/zulu":{"saved":false}},"questions":{"own":{"prompt":"Keep?","choices":[false,true]}},"custom":"keep"}"#,
            vec![
                ("\"../old\"", true, ", \"../z\", \"../a\""),
                ("\"saved\":false", true, ", \"alpha\": 0, \"zeta\": \"\""),
                (
                    "\"saved\":false}",
                    true,
                    ", \"@team/alpha\": {\"alpha\":true, \"zeta\": [1,\"x\"]}",
                ),
            ],
        ),
        (
            F::Jsonc,
            "{\n  \"name\":\"app\",\n  \"dependencies\":[\"../old\" /* old */],\n  \"answers\":{\"@team/zulu\":{\"saved\":false /* saved */} /* source */},\n  \"questions\":{\"own\":{\"prompt\":\"Keep?\",\"choices\":[false,true]}},\n  \"custom\":\"keep\"\n}\n",
            vec![
                ("\"../old\"", true, ","),
                ("/* old */", true, " \"../z\", \"../a\""),
                ("\"saved\":false", true, ","),
                ("/* saved */", true, " \"alpha\": 0, \"zeta\": \"\""),
                ("false /* saved */}", true, ","),
                (
                    "/* source */",
                    true,
                    " \"@team/alpha\": {\"alpha\":true, \"zeta\": [1,\"x\"]}",
                ),
            ],
        ),
        (
            F::Yaml,
            "name: app\ndependencies:\n  - '../old' # old\nanswers:\n  '@team/zulu':\n    saved: false # saved\n    # group footer\n  # answers footer\nquestions: {own: {prompt: 'Keep?', choices: [false, true]}}\ncustom: keep\n",
            vec![
                ("answers:\n", false, "  - \"../z\"\n  - \"../a\"\n"),
                (
                    "    # group footer",
                    false,
                    "    \"alpha\": 0\n    \"zeta\": \"\"\n",
                ),
                (
                    "  # answers footer",
                    false,
                    "  \"@team/alpha\": {\"alpha\":true, \"zeta\": [1,\"x\"]}\n",
                ),
            ],
        ),
        (
            F::Yml,
            "name: app\ndependencies: ['../old'] # old\nanswers: {'@team/zulu': {saved: false}} # answers\nquestions: {own: {prompt: 'Keep?', choices: [false, true]}}\ncustom: keep\n",
            vec![
                ("'../old'", true, ", \"../z\", \"../a\""),
                ("saved: false", true, ", \"alpha\": 0, \"zeta\": \"\""),
                (
                    "saved: false}",
                    true,
                    ", \"@team/alpha\": {\"alpha\":true, \"zeta\": [1,\"x\"]}",
                ),
            ],
        ),
        (
            F::Toml,
            "name='app'\ndependencies=['../old'] # old\nquestions.own = { prompt = 'Keep?', choices = [false, true] }\ncustom='keep'\n# source section\n[answers.'@team/zulu']\nsaved=false # saved\n# group footer\n\n[tail]\nvalue='keep'\n",
            vec![
                ("'../old'", true, ", \"../z\", \"../a\""),
                (
                    "# source section",
                    false,
                    "\"answers\".\"@team/alpha\" = { alpha = true, \"zeta\" = [1, \"x\"] }\n",
                ),
                ("# group footer", false, "\"alpha\" = 0\n\"zeta\" = \"\"\n"),
            ],
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        fs::create_dir(&app).unwrap();
        let path = app.join(format.filename());
        fs::write(&path, source).unwrap();
        for (directory, document) in [
            ("old", json!({"name":"old"})),
            (
                "z",
                json!({"name":"@team/zulu","questions":{"zeta":true,"alpha":true}}),
            ),
            (
                "a",
                json!({"name":"@team/alpha","questions":{"zeta":true,"alpha":true}}),
            ),
        ] {
            let directory = root.path().join(directory);
            fs::create_dir(&directory).unwrap();
            fs::write(directory.join("layer.json"), document.to_string()).unwrap();
        }
        let plan = prepare_add(&app, &["../z".into(), "../a".into(), "../z/./".into()]).unwrap();
        let questions = prepare_questions(&plan).unwrap();
        assert_eq!(
            questions
                .missing()
                .iter()
                .map(|q| (q.layer_name.as_str(), q.id.as_str()))
                .collect::<Vec<_>>(),
            [
                ("@team/zulu", "alpha"),
                ("@team/zulu", "zeta"),
                ("@team/alpha", "alpha"),
                ("@team/alpha", "zeta")
            ]
        );
        let supplied = SuppliedAnswers::from_value(
            json!({"@team/zulu":{"zeta":"","alpha":0},"@team/alpha":{"zeta":[1,"x"],"alpha":true}}),
            None,
        )
        .unwrap();
        let additions = questions.complete(&supplied).unwrap();
        let candidate = append_dependencies_and_answers(
            plan.current(),
            &plan.new_references().collect::<Vec<_>>(),
            &additions,
        )
        .unwrap();
        let insertions = sites
            .iter()
            .map(|(marker, after, text)| {
                let offset = source.find(*marker).expect("fixture marker")
                    + if *after { marker.len() } else { 0 };
                (offset, *text)
            })
            .collect::<Vec<_>>();
        insertion_oracle::assert_insertions(source, &candidate, &insertions);
        let mut expected = json!({
            "name":"app",
            "dependencies":["../old","../z","../a"],
            "answers":{
                "@team/zulu":{"saved":false,"alpha":0,"zeta":""},
                "@team/alpha":{"alpha":true,"zeta":[1,"x"]}
            },
            "questions":{"own":{"prompt":"Keep?","choices":[false,true]}},
            "custom":"keep"
        });
        if format == F::Toml {
            expected["tail"] = json!({"value":"keep"});
        }
        let decoded = parse_source(Path::new(format.filename()), format, candidate).unwrap();
        assert_eq!(decoded.document, expected);
        assert_eq!(fs::read_to_string(&path).unwrap(), source);
        assert_eq!(
            fs::read_dir(&app).unwrap().count(),
            1,
            "preparation must not stage"
        );
    }
}
