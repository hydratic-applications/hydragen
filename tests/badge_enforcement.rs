use hydragen::badges::{
    enforcement::{
        self, ActionsApp, ClassicResponse, DetailResponse, Error, Intent, PageResponse, Plan,
        Scope, Snapshot,
    },
    workflow::REQUIRED_CONTEXT,
};
use serde_json::{Value, json};

fn scope() -> Scope {
    Scope::new("github.com", "example", "project").unwrap()
}

fn app(id: u64) -> ActionsApp {
    ActionsApp::from_response(
        200,
        &json!({"id": id, "slug": "github-actions", "owner": {"login": "github"}}),
    )
    .unwrap()
}

fn repository() -> Value {
    json!({"full_name": "example/project", "default_branch": "main"})
}

fn expected(id: u64) -> Value {
    json!({
        "name": "Hydragen badge",
        "target": "branch",
        "enforcement": "active",
        "conditions": {"ref_name": {"include": ["~DEFAULT_BRANCH"], "exclude": []}},
        "bypass_actors": [],
        "rules": [{
            "type": "required_status_checks",
            "parameters": {
                "strict_required_status_checks_policy": false,
                "do_not_enforce_on_create": true,
                "required_status_checks": [{
                    "context": REQUIRED_CONTEXT,
                    "integration_id": id
                }]
            }
        }]
    })
}

fn rule(id: u64) -> Value {
    let mut value = expected(98765);
    value["id"] = json!(id);
    value["source_type"] = json!("Repository");
    value["source"] = json!("example/project");
    value
}

fn summary(rule: &Value) -> Value {
    let mut value = serde_json::Map::new();
    for key in [
        "id",
        "name",
        "target",
        "enforcement",
        "source_type",
        "source",
    ] {
        value.insert(key.to_owned(), rule[key].clone());
    }
    Value::Object(value)
}

fn snapshot(rules: &[Value]) -> Result<Snapshot, Error> {
    snapshot_classic(rules, 404, &json!({"message": "Not Found"}))
}

fn snapshot_classic(rules: &[Value], status: u16, classic: &Value) -> Result<Snapshot, Error> {
    let scope = scope();
    let page = Value::Array(rules.iter().map(summary).collect());
    let details: Vec<_> = rules
        .iter()
        .map(|body| DetailResponse {
            scope: &scope,
            status: 200,
            body,
        })
        .collect();
    Snapshot::from_responses(
        &scope,
        &repository(),
        &[PageResponse {
            scope: &scope,
            page: 1,
            status: 200,
            headers: "",
            body: &page,
        }],
        &details,
        ClassicResponse {
            scope: &scope,
            branch: "main",
            status,
            body: classic,
        },
    )
}

fn decide(rules: &[Value]) -> Result<Plan, Error> {
    enforcement::plan(Intent::Require, REQUIRED_CONTEXT, || {
        Ok((app(98765), snapshot(rules)?))
    })
}

#[test]
fn omitted_intent_never_acquires_or_validates_any_evidence() {
    assert_eq!(
        enforcement::plan(Intent::Omitted, "\0malformed", || {
            panic!("must not decode app metadata or acquire policy")
        }),
        Ok(Plan::Uninspected)
    );
}

#[test]
fn exact_additive_creation_payload_without_prior_run_or_guessed_id() {
    for id in [1, 98765, u64::MAX] {
        let outcome = enforcement::plan(Intent::Require, REQUIRED_CONTEXT, || {
            Ok((app(id), snapshot(&[])?))
        })
        .unwrap();
        assert_eq!(
            outcome,
            Plan::Create {
                payload: expected(id)
            }
        );
    }
}

#[test]
fn explicit_context_is_used_without_a_second_default() {
    let outcome = enforcement::plan(Intent::Require, "Trusted caller / Job", || {
        Ok((app(7), snapshot(&[])?))
    })
    .unwrap();
    let Plan::Create { payload } = outcome else {
        panic!("expected creation plan")
    };
    assert_eq!(
        payload["rules"][0]["parameters"]["required_status_checks"],
        json!([{"context": "Trusted caller / Job", "integration_id": 7}])
    );
}

#[test]
fn malformed_context_refuses_before_acquisition() {
    for context in ["", " leading", "trailing ", "a\nb"] {
        assert_eq!(
            enforcement::plan(Intent::Require, context, || panic!("not needed")),
            Err(Error::InvalidContext)
        );
    }
}

#[test]
fn app_identity_requires_metadata_not_a_bare_number() {
    for value in [
        json!(98765),
        json!({"id":98765}),
        json!({"id":0,"slug":"github-actions","owner":{"login":"github"}}),
        json!({"id":-1,"slug":"github-actions","owner":{"login":"github"}}),
        json!({"id":1.5,"slug":"github-actions","owner":{"login":"github"}}),
        json!({"id":"98765","slug":"github-actions","owner":{"login":"github"}}),
        json!({"id":98765,"slug":"other","owner":{"login":"github"}}),
        json!({"id":98765,"slug":"github-actions","owner":{"login":"other"}}),
    ] {
        assert_eq!(
            ActionsApp::from_response(200, &value),
            Err(Error::InvalidApp)
        );
    }
}

#[test]
fn app_request_refusal_is_not_missing_policy() {
    assert_eq!(
        ActionsApp::from_response(403, &json!({"message":"not retained"})),
        Err(Error::Refused(403))
    );
}

#[test]
fn exact_rule_is_idempotently_satisfied() {
    assert_eq!(decide(&[rule(42)]), Ok(Plan::Satisfied { ruleset_id: 42 }));
}

#[test]
fn created_payload_when_observed_later_is_satisfied_without_another_create() {
    let Plan::Create { mut payload } = decide(&[]).unwrap() else {
        panic!("expected create")
    };
    payload["id"] = json!(58);
    payload["source_type"] = json!("Repository");
    payload["source"] = json!("example/project");
    assert_eq!(decide(&[payload]), Ok(Plan::Satisfied { ruleset_id: 58 }));
}

#[test]
fn inherited_organisation_rule_can_supply_durable_coverage() {
    let mut inherited = rule(12);
    inherited["name"] = json!("Organisation baseline");
    inherited["source_type"] = json!("Organization");
    inherited["source"] = json!("example");
    assert_eq!(decide(&[inherited]), Ok(Plan::Satisfied { ruleset_id: 12 }));
}

#[test]
fn unrelated_stricter_rules_are_not_modified_or_copied_into_creation() {
    let mut existing = rule(2);
    existing["name"] = json!("Reviews");
    existing["rules"] =
        json!([{"type":"pull_request","parameters":{"required_approving_review_count":4}}]);
    existing["bypass_actors"] = json!([{"actor_id":7,"actor_type":"Team","bypass_mode":"always"}]);
    let before = existing.clone();
    assert_eq!(
        decide(std::slice::from_ref(&existing)),
        Ok(Plan::Create {
            payload: expected(98765)
        })
    );
    assert_eq!(existing, before);
}

#[test]
fn stricter_satisfying_rule_preserves_strict_policy_extra_checks_and_reviews() {
    let mut existing = rule(3);
    existing["name"] = json!("Shared checks");
    existing["rules"][0]["parameters"]["strict_required_status_checks_policy"] = json!(true);
    existing["rules"][0]["parameters"]["required_status_checks"]
        .as_array_mut()
        .unwrap()
        .push(json!({"context":"Other check","integration_id":44}));
    existing["rules"]
        .as_array_mut()
        .unwrap()
        .push(json!({"type":"pull_request"}));
    let before = existing.clone();
    assert_eq!(
        decide(std::slice::from_ref(&existing)),
        Ok(Plan::Satisfied { ruleset_id: 3 })
    );
    assert_eq!(existing, before);
}

#[test]
fn classic_literal_default_branch_alone_does_not_supply_durable_role_coverage() {
    let classic = json!({
        "required_status_checks": {
            "strict": true,
            "contexts": [REQUIRED_CONTEXT],
            "checks": [{"context": REQUIRED_CONTEXT, "app_id":98765}]
        },
        "required_pull_request_reviews": {"required_approving_review_count":3}
    });
    let before = classic.clone();
    assert_eq!(
        enforcement::plan(Intent::Require, REQUIRED_CONTEXT, || {
            Ok((app(98765), snapshot_classic(&[], 200, &classic)?))
        }),
        Ok(Plan::Create {
            payload: expected(98765)
        })
    );
    assert_eq!(classic, before);
}

#[test]
fn same_name_altered_content_conflicts_instead_of_claiming_ownership() {
    for field in ["strict", "rule", "disabled", "target"] {
        let mut existing = rule(3);
        match field {
            "strict" => {
                existing["rules"][0]["parameters"]["strict_required_status_checks_policy"] =
                    json!(true)
            }
            "rule" => existing["rules"]
                .as_array_mut()
                .unwrap()
                .push(json!({"type":"deletion"})),
            "disabled" => existing["enforcement"] = json!("disabled"),
            _ => existing["target"] = json!("tag"),
        }
        assert!(matches!(decide(&[existing]), Err(Error::Conflict(_))));
    }
}

#[test]
fn wrong_app_refuses_even_when_another_rule_satisfies() {
    let mut wrong = rule(2);
    wrong["name"] = json!("Other");
    wrong["rules"][0]["parameters"]["required_status_checks"][0]["integration_id"] = json!(11);
    assert_eq!(
        decide(&[rule(1), wrong]),
        Err(Error::Conflict("badge-check app binding"))
    );
}

#[test]
fn missing_or_unbound_app_is_not_weakened() {
    for value in [Value::Null, json!(-1), json!(0), json!("98765")] {
        let mut existing = rule(2);
        existing["rules"][0]["parameters"]["required_status_checks"][0]["integration_id"] = value;
        assert_eq!(
            decide(&[existing]),
            Err(Error::Malformed("badge-check app binding"))
        );
    }
}

#[test]
fn classic_wrong_or_missing_app_refuses_instead_of_dropping_binding() {
    for id in [Value::Null, json!(42)] {
        let classic = json!({"required_status_checks":{
            "strict":false,"checks":[{"context":REQUIRED_CONTEXT,"app_id":id}]
        }});
        assert!(
            enforcement::plan(Intent::Require, REQUIRED_CONTEXT, || {
                Ok((app(98765), snapshot_classic(&[], 200, &classic)?))
            })
            .is_err()
        );
    }
}

#[test]
fn missing_explicit_bypass_evidence_is_incomplete_not_absence() {
    let mut existing = rule(4);
    existing.as_object_mut().unwrap().remove("bypass_actors");
    assert_eq!(decide(&[existing]), Err(Error::Malformed("bypass_actors")));
}

#[test]
fn existing_badge_bypass_is_unsupported_not_satisfied_or_rewritten() {
    let mut existing = rule(4);
    existing["bypass_actors"] =
        json!([{"actor_type":"Integration","actor_id":3,"bypass_mode":"always"}]);
    assert_eq!(
        decide(&[existing]),
        Err(Error::Unsupported("badge-check bypass actors"))
    );
}

#[test]
fn unsupported_selectors_including_all_are_not_silently_satisfied_or_added() {
    for selector in ["~ALL", "refs/heads/main", "refs/heads/*"] {
        let mut existing = rule(4);
        existing["name"] = json!("Existing");
        existing["conditions"]["ref_name"]["include"] = json!([selector]);
        assert_eq!(
            decide(&[existing]),
            Err(Error::Unsupported("durable default-role coverage"))
        );
    }
}

#[test]
fn excludes_and_extra_conditions_refuse_relevant_unknown_semantics() {
    let mut excluded = rule(4);
    excluded["conditions"]["ref_name"]["exclude"] = json!(["refs/heads/main"]);
    assert!(matches!(decide(&[excluded]), Err(Error::Unsupported(_))));
    let mut extra = rule(4);
    extra["conditions"]["repository_name"] = json!({"include":["project"]});
    assert_eq!(
        decide(&[extra]),
        Err(Error::Unsupported("badge-check conditions"))
    );
}

#[test]
fn unknown_check_parameters_refuse() {
    let mut existing = rule(4);
    existing["rules"][0]["parameters"]["future_policy"] = json!(true);
    assert_eq!(
        decide(&[existing]),
        Err(Error::Unsupported("required-check semantics"))
    );
}

#[test]
fn unknown_matching_rule_object_keys_refuse_even_after_other_satisfaction() {
    let mut existing = rule(4);
    existing["name"] = json!("Existing policy");
    existing["rules"][0]["future_policy"] = json!(true);
    assert_eq!(
        decide(std::slice::from_ref(&existing)),
        Err(Error::Unsupported("required-check rule semantics"))
    );
    assert_eq!(
        decide(&[rule(1), existing.clone()]),
        Err(Error::Unsupported("required-check rule semantics"))
    );
    assert_eq!(
        decide(&[existing, rule(1)]),
        Err(Error::Unsupported("required-check rule semantics"))
    );
}

#[test]
fn unknown_rule_object_keys_remain_uninterpreted_for_unrelated_contexts_and_types() {
    let mut existing = rule(4);
    existing["name"] = json!("Existing policy");
    existing["rules"][0]["future_policy"] = json!(true);
    existing["rules"][0]["parameters"]["required_status_checks"][0]["context"] =
        json!("Unrelated check");
    existing["rules"].as_array_mut().unwrap().push(json!({
        "type": "pull_request",
        "future_policy": true
    }));
    let before = existing.clone();
    assert_eq!(
        decide(std::slice::from_ref(&existing)),
        Ok(Plan::Create {
            payload: expected(98765)
        })
    );
    assert_eq!(existing, before);
}

#[test]
fn creation_exemption_is_required_and_never_invented_for_existing_policy() {
    let mut existing = rule(4);
    existing["rules"][0]["parameters"]["do_not_enforce_on_create"] = json!(false);
    assert_eq!(
        decide(&[existing]),
        Err(Error::Conflict("badge-check creation exemption"))
    );
    let mut missing = rule(4);
    missing["rules"][0]["parameters"]
        .as_object_mut()
        .unwrap()
        .remove("do_not_enforce_on_create");
    assert_eq!(
        decide(&[missing]),
        Err(Error::Malformed("creation exemption"))
    );
}

fn supplied(
    page_bodies: &[Value],
    numbers: &[usize],
    headers: &[&str],
    details: &[Value],
) -> Result<Snapshot, Error> {
    let scope = scope();
    let pages: Vec<_> = page_bodies
        .iter()
        .enumerate()
        .map(|(i, body)| PageResponse {
            scope: &scope,
            page: numbers[i],
            status: 200,
            headers: headers[i],
            body,
        })
        .collect();
    let details: Vec<_> = details
        .iter()
        .map(|body| DetailResponse {
            scope: &scope,
            status: 200,
            body,
        })
        .collect();
    Snapshot::from_responses(
        &scope,
        &repository(),
        &pages,
        &details,
        ClassicResponse {
            scope: &scope,
            branch: "main",
            status: 404,
            body: &json!({"message":"Not Found"}),
        },
    )
}

const NEXT: &str = "Link: <https://api.github.com/repos/example/project/rulesets?includes_parents=true&per_page=100&page=2>; rel=\"next\"\r\n";

#[test]
fn missing_details_duplicate_details_and_duplicate_summaries_refuse() {
    let entry = rule(4);
    let page = json!([summary(&entry)]);
    assert!(matches!(
        supplied(&[page.clone()], &[1], &[""], &[]),
        Err(Error::Incomplete(_))
    ));
    assert!(matches!(
        supplied(&[page], &[1], &[""], &[entry.clone(), entry.clone()]),
        Err(Error::Incomplete(_))
    ));
    assert!(matches!(
        supplied(
            &[json!([summary(&entry), summary(&entry)])],
            &[1],
            &[""],
            &[entry]
        ),
        Err(Error::Incomplete(_))
    ));
}

#[test]
fn sequential_two_page_completion_is_validated_from_raw_headers() {
    let entry = rule(4);
    let snapshot = supplied(
        &[json!([]), json!([summary(&entry)])],
        &[1, 2],
        &[NEXT, ""],
        &[entry],
    )
    .unwrap();
    assert_eq!(
        enforcement::plan(Intent::Require, REQUIRED_CONTEXT, || Ok((
            app(98765),
            snapshot
        ))),
        Ok(Plan::Satisfied { ruleset_id: 4 })
    );
}

#[test]
fn truncated_or_unlinked_or_reordered_pages_are_not_absence() {
    for result in [
        supplied(&[json!([])], &[1], &[NEXT], &[]),
        supplied(&[json!([]), json!([])], &[1, 2], &["", ""], &[]),
        supplied(&[json!([]), json!([])], &[1, 3], &[NEXT, ""], &[]),
        supplied(&[], &[], &[], &[]),
    ] {
        assert!(matches!(result, Err(Error::Incomplete(_))));
    }
}

#[test]
fn full_terminal_page_and_more_than_a_page_refuse() {
    let page = Value::Array(
        (1..=100)
            .map(|id| {
                let mut entry = summary(&rule(id));
                entry["target"] = json!("tag");
                entry["name"] = json!("Unrelated");
                entry
            })
            .collect(),
    );
    assert!(matches!(
        supplied(&[page], &[1], &[""], &[]),
        Err(Error::Incomplete(_))
    ));
    assert_eq!(
        supplied(&[json!(vec![Value::Null; 101])], &[1], &[""], &[]).unwrap_err(),
        Error::Limit("page entries")
    );
}

#[test]
fn page_and_detail_budgets_refuse_instead_of_using_partial_state() {
    assert_eq!(
        supplied(
            &[json!([]), json!([]), json!([])],
            &[1, 2, 3],
            &[NEXT, NEXT, ""],
            &[]
        )
        .unwrap_err(),
        Error::Limit("ruleset pages")
    );
    let rules: Vec<_> = (1..=9).map(rule).collect();
    assert_eq!(
        snapshot(&rules).unwrap_err(),
        Error::Limit("relevant details")
    );
}

#[test]
fn untrusted_link_hosts_paths_parameters_and_over_budget_destinations_refuse() {
    for link in [
        NEXT.replace("api.github.com", "evil.example"),
        NEXT.replace("example/project", "other/project"),
        NEXT.replace("includes_parents=true", "includes_parents=false"),
        NEXT.replace("page=2", "page=3"),
        format!("{NEXT}{NEXT}"),
    ] {
        assert!(supplied(&[json!([])], &[1], &[&link], &[]).is_err());
    }
}

#[test]
fn repository_and_source_scope_cannot_be_substituted() {
    let mut wrong = rule(1);
    wrong["source"] = json!("other/project");
    assert_eq!(snapshot(&[wrong]).unwrap_err(), Error::ScopeMismatch);
    let mut parent = rule(1);
    parent["source_type"] = json!("Organization");
    parent["source"] = json!("other");
    assert_eq!(snapshot(&[parent]).unwrap_err(), Error::ScopeMismatch);
    let scope = scope();
    assert_eq!(
        Snapshot::from_responses(
            &scope,
            &json!({"full_name":"other/project","default_branch":"main"}),
            &[],
            &[],
            ClassicResponse {
                scope: &scope,
                branch: "main",
                status: 404,
                body: &json!({"message":"Not Found"})
            }
        )
        .unwrap_err(),
        Error::ScopeMismatch
    );
}

#[test]
fn detail_summary_mismatch_is_not_trusted() {
    let entry = rule(4);
    let mut changed = entry.clone();
    changed["enforcement"] = json!("disabled");
    assert_eq!(
        supplied(&[json!([summary(&entry)])], &[1], &[""], &[changed]).unwrap_err(),
        Error::ScopeMismatch
    );
}

#[test]
fn explicit_refusal_returns_error_without_a_partial_plan() {
    assert_eq!(
        enforcement::plan(Intent::Require, REQUIRED_CONTEXT, || Err(Error::Refused(
            403
        ))),
        Err(Error::Refused(403))
    );
    assert_eq!(
        snapshot_classic(&[], 403, &json!({"message":"Forbidden"})).unwrap_err(),
        Error::Refused(403)
    );
}

#[test]
fn unknown_targets_or_missing_enumeration_fields_refuse() {
    let mut unknown = rule(4);
    unknown["target"] = json!("future");
    assert_eq!(
        snapshot(&[unknown]).unwrap_err(),
        Error::Unsupported("ruleset target")
    );
    let mut missing = summary(&rule(4));
    missing.as_object_mut().unwrap().remove("source");
    assert_eq!(
        supplied(&[json!([missing])], &[1], &[""], &[]).unwrap_err(),
        Error::Malformed("source")
    );
}

#[test]
fn raw_success_status_headers_are_supported_but_multiple_blocks_are_not() {
    assert!(
        supplied(
            &[json!([])],
            &[1],
            &["HTTP/2.0 200 OK\r\nX-Test: value\r\n"],
            &[]
        )
        .is_ok()
    );
    for headers in [
        "HTTP/2.0 403 Forbidden\r\n",
        "HTTP/2.0 200 OK\r\nHTTP/2.0 200 OK\r\n",
        "X-Test: value\r\nHTTP/2.0 200 OK\r\n",
        "Not a header",
    ] {
        assert!(supplied(&[json!([])], &[1], &[headers], &[]).is_err());
    }
}

#[test]
fn relevant_unknown_root_semantics_and_absent_app_fields_refuse() {
    let mut existing = rule(4);
    existing["future_policy"] = json!(true);
    assert_eq!(
        decide(&[existing]),
        Err(Error::Unsupported("ruleset semantics"))
    );
    let mut missing = rule(4);
    missing["rules"][0]["parameters"]["required_status_checks"][0]
        .as_object_mut()
        .unwrap()
        .remove("integration_id");
    assert_eq!(
        decide(&[missing]),
        Err(Error::Malformed("badge-check app binding"))
    );
}

#[test]
fn classic_request_scope_and_default_branch_must_match() {
    let scope = scope();
    let other = Scope::new("github.com", "other", "project").unwrap();
    for (request_scope, branch) in [(&other, "main"), (&scope, "old-default")] {
        assert_eq!(
            Snapshot::from_responses(
                &scope,
                &repository(),
                &[PageResponse {
                    scope: &scope,
                    page: 1,
                    status: 200,
                    headers: "",
                    body: &json!([])
                }],
                &[],
                ClassicResponse {
                    scope: request_scope,
                    branch,
                    status: 404,
                    body: &json!({"message":"Not Found"})
                }
            )
            .unwrap_err(),
            Error::ScopeMismatch
        );
    }
}

#[test]
fn page_refusal_and_detail_refusal_never_become_complete_empty_evidence() {
    let scope = scope();
    assert_eq!(
        Snapshot::from_responses(
            &scope,
            &repository(),
            &[PageResponse {
                scope: &scope,
                page: 1,
                status: 403,
                headers: "",
                body: &json!([])
            }],
            &[],
            ClassicResponse {
                scope: &scope,
                branch: "main",
                status: 404,
                body: &json!({"message":"Not Found"})
            }
        )
        .unwrap_err(),
        Error::Refused(403)
    );
    let existing = rule(4);
    assert_eq!(
        Snapshot::from_responses(
            &scope,
            &repository(),
            &[PageResponse {
                scope: &scope,
                page: 1,
                status: 200,
                headers: "",
                body: &json!([summary(&existing)])
            }],
            &[DetailResponse {
                scope: &scope,
                status: 404,
                body: &existing
            }],
            ClassicResponse {
                scope: &scope,
                branch: "main",
                status: 404,
                body: &json!({"message":"Not Found"})
            }
        )
        .unwrap_err(),
        Error::Refused(404)
    );
}

#[test]
fn exactly_eight_relevant_details_are_supported() {
    let rules: Vec<_> = (1..=8)
        .map(|id| {
            let mut value = rule(id);
            value["name"] = json!(format!("Policy {id}"));
            value
        })
        .collect();
    assert_eq!(decide(&rules), Ok(Plan::Satisfied { ruleset_id: 1 }));
}

#[test]
fn legacy_classic_context_without_bound_check_is_not_accepted_as_absence() {
    let classic = json!({"required_status_checks":{
        "strict":false,"contexts":[REQUIRED_CONTEXT],"checks":[]
    }});
    assert_eq!(
        enforcement::plan(Intent::Require, REQUIRED_CONTEXT, || {
            Ok((app(98765), snapshot_classic(&[], 200, &classic)?))
        }),
        Err(Error::Malformed("badge-check app binding"))
    );
}

#[test]
fn malformed_bypass_actor_shapes_are_rejected_even_in_unrelated_rules() {
    let mut existing = rule(4);
    existing["name"] = json!("Unrelated");
    existing["rules"] = json!([{"type":"deletion"}]);
    existing["bypass_actors"] = json!([null]);
    assert_eq!(
        snapshot(&[existing]).unwrap_err(),
        Error::Malformed("actor_type")
    );
}

#[test]
fn complete_two_hundred_entry_snapshot_needs_explicit_terminal_evidence() {
    let entries: Vec<_> = (1..=200)
        .map(|id| {
            let mut value = summary(&rule(id));
            value["name"] = json!("Unrelated tag policy");
            value["target"] = json!("tag");
            value
        })
        .collect();
    let pages = [json!(&entries[..100]), json!(&entries[100..])];
    let last = NEXT.replace("rel=\"next\"", "rel=\"last\"");
    assert!(supplied(&pages, &[1, 2], &[NEXT, &last], &[]).is_ok());
    assert!(matches!(
        supplied(&pages, &[1, 2], &[NEXT, ""], &[]),
        Err(Error::Incomplete("full terminal page"))
    ));
}
