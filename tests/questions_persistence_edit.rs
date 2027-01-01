use std::fs;
use std::path::Path;

use hydragen::dependencies::prepare_add;
use hydragen::layer_manifest::{
    LayerManifestFormat as F, edit::append_dependencies_and_answers, parse_source,
};
use hydragen::questions::{SuppliedAnswers, prepare_questions};
use serde_json::json;

#[test]
fn combined_candidates_keep_request_order_and_all_values_while_canonicalizing_five_formats() {
    for (format, source) in [
        (
            F::Json,
            r#"{"hydragen":"=0.0.1","name":"app","dependencies":["../old","../z"],"answers":{"../z":{"saved":false}},"questions":{"own":{"prompt":"Keep?","choices":[false,true]}},"custom":"keep"}"#,
        ),
        (
            F::Jsonc,
            "{\n\"hydragen\":\"=0.0.1\",\"name\":\"app\",\"dependencies\":[\"../old\" /* old */,\"../z\"],\n\"answers\":{\"../z\":{\"saved\":false /* saved */}},\n\"questions\":{\"own\":{\"prompt\":\"Keep?\",\"choices\":[false,true]}},\"custom\":\"keep\"\n}\n",
        ),
        (
            F::Yaml,
            "name: app\nhydragen: =0.0.1\ndependencies:\n  - '../old' # old\n  - '../z'\nanswers:\n  '../z':\n    saved: false # saved\nquestions: {own: {prompt: 'Keep?', choices: [false, true]}}\ncustom: keep\n",
        ),
        (
            F::Yml,
            "name: app\nhydragen: =0.0.1\ndependencies: ['../old', '../z'] # old\nanswers: {'../z': {saved: false}}\nquestions: {own: {prompt: 'Keep?', choices: [false, true]}}\ncustom: keep\n",
        ),
        (
            F::Toml,
            "name='app'\nhydragen = '=0.0.1'\ndependencies=['../old','../z'] # old\nquestions.own = { prompt = 'Keep?', choices = [false, true] }\ncustom='keep'\n[answers.'../z']\nsaved=false # saved\n",
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        fs::create_dir(&app).unwrap();
        let path = app.join(format.filename());
        fs::write(&path, source).unwrap();
        for (directory, document) in [
            ("old", json!({"hydragen":"=0.0.1", "name":"old"})),
            (
                "z",
                json!({"hydragen":"=0.0.1", "name":"@team/zulu","questions":{"zeta":{"optional":true},"alpha":true}}),
            ),
            (
                "a",
                json!({"hydragen":"=0.0.1", "name":"@team/alpha","questions":{"zeta":true,"alpha":true}}),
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
            json!({"../z":{"zeta":"","alpha":0},"../a":{"zeta":[1,"x"],"alpha":true}}),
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
        let expected = json!({
            "hydragen":"=0.0.1", "name":"app", "dependencies":["../old","../z","../a"],
            "answers":{
                "../z":{"saved":false,"alpha":0,"zeta":""},
                "../a":{"alpha":true,"zeta":[1,"x"]}
            },
            "questions":{"own":{"prompt":"Keep?","choices":[false,true]}}, "custom":"keep"
        });
        let decoded =
            parse_source(Path::new(format.filename()), format, candidate.clone()).unwrap();
        assert_eq!(decoded.document, expected);
        assert!(!candidate.contains("# saved"));
        assert!(!candidate.contains("/* saved */"));
        assert_eq!(
            hydragen::layer_manifest::edit::append_dependencies(&decoded, &[]).unwrap(),
            candidate
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), source);
        assert_eq!(
            fs::read_dir(&app).unwrap().count(),
            1,
            "preparation must not stage"
        );
    }
}
