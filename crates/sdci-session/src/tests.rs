//! Flow, boundary and decision tests. Fictional inputs only.

use sdci_core::{AnswerFile, Answers, DomainId, Row};
use serde_json::{Value, json};

use crate::*;

fn fixture(name: &str) -> Answers {
    let path = format!("{}/../../fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str::<AnswerFile>(&std::fs::read_to_string(path).unwrap())
        .unwrap()
        .into_answers()
}

fn fictional() -> (Answers, Answers) {
    (
        fixture("Fictional_A_v0.1.json"),
        fixture("Fictional_B_v0.1.json"),
    )
}

fn as_json(view: &View) -> Value {
    serde_json::to_value(view).unwrap()
}

/// Answers a whole turn from the consent screen through the private review.
fn take_turn(session: &mut Session, answers: &Answers) -> View {
    let mut view = session.participate(session.revision(), true, true).unwrap();
    for domain in DomainId::all() {
        let destination = match DomainId::new(domain.get() + 1) {
            Some(next) => EntryTarget::Domain { id: next.get() },
            None => EntryTarget::Review,
        };
        view = session
            .move_entry(MoveEntry {
                expected_revision: view.revision(),
                from_domain: domain.get(),
                ratings: answers.row(domain),
                destination,
            })
            .unwrap();
    }
    view
}

/// Runs both private turns and stops at B's first reveal decision.
fn to_reveal(a: &Answers, b: &Answers) -> Session {
    let mut session = Session::new();
    session.begin(session.revision()).unwrap();
    take_turn(&mut session, a);
    session.finalize(session.revision()).unwrap();
    session.accept_handoff(session.revision()).unwrap();
    take_turn(&mut session, b);
    session.finalize(session.revision()).unwrap();
    session
}

fn reveal(session: &mut Session, first: bool, second: bool) -> View {
    session.submit_reveal(session.revision(), first).unwrap();
    session.accept_handoff(session.revision()).unwrap();
    session.submit_reveal(session.revision(), second).unwrap()
}

fn to_results(a: &Answers, b: &Answers) -> Session {
    let mut session = to_reveal(a, b);
    let view = reveal(&mut session, true, true);
    assert_eq!(view.phase(), "Results");
    session
}

fn approve(scope_partner: bool, domains: &[u8]) -> ExportVote {
    ExportVote {
        agree: true,
        ack_partner_averages: scope_partner,
        ack_domains: domains.to_vec(),
    }
}

fn decline() -> ExportVote {
    ExportVote {
        agree: false,
        ack_partner_averages: false,
        ack_domains: vec![],
    }
}

/// Opens a report attempt, sets the scope and destination and freezes it.
fn to_export_votes(session: &mut Session, partner: bool, domains: &[u8]) {
    session.propose_export(session.revision()).unwrap();
    session
        .set_export_scope(session.revision(), partner, domains.to_vec(), Paper::Letter)
        .unwrap();
    session
        .set_destination(
            session.revision(),
            "C:\\Private".into(),
            "Summary.pdf".into(),
        )
        .unwrap();
    session.freeze_proposal(session.revision()).unwrap();
}

fn export_votes(session: &mut Session, first: ExportVote, second: ExportVote) -> View {
    session.accept_handoff(session.revision()).unwrap();
    session
        .submit_export_vote(session.revision(), first)
        .unwrap();
    session.accept_handoff(session.revision()).unwrap();
    session
        .submit_export_vote(session.revision(), second)
        .unwrap()
}

// ----- the full flow -------------------------------------------------------

#[test]
fn the_fictional_pair_reaches_the_published_results() {
    let (a, b) = fictional();
    let session = to_results(&a, &b);
    let view = as_json(&session.view());
    let results = &view["results"];
    assert_eq!(results["individual"]["a"]["mean"], "8.17");
    assert_eq!(results["individual"]["b"]["mean"], "8.06");
    assert_eq!(results["profile"]["pair"], "8.11");
    assert_eq!(results["feltCloseness"]["a"], "8.67");
    assert_eq!(results["feltCloseness"]["b"], "8.00");
    assert_eq!(results["feltCloseness"]["pair"], "8.33");
    assert_eq!(results["profile"]["meanDomainGap"], "0.83");
    assert_eq!(results["profile"]["differenceOfMeans"], "0.11");
    assert_eq!(results["domains"][11]["gap"], "1.67");
    assert_eq!(results["auxiliary"]["a"]["own"]["signed"], "0.50");
    assert_eq!(results["auxiliary"]["b"]["predictNow"]["mae"], "0.58");
    assert_eq!(view["canExport"], true);
    assert_eq!(view["notice"], Value::Null);
}

#[test]
fn partial_coverage_follows_the_build_brief_exit_check() {
    let (a, mut b) = fictional();
    for id in 1..=3 {
        let domain = DomainId::new(id).unwrap();
        let mut slots = *b.row(domain).slots();
        slots[2] = None;
        b.set_row(domain, Row::new(slots));
    }
    let view = as_json(&to_results(&a, &b).view());
    let results = &view["results"];
    assert_eq!(results["individual"]["a"]["mean"], "8.17");
    assert_eq!(results["feltCloseness"]["a"], "8.67");
    assert_eq!(results["feltCloseness"]["pair"], Value::Null);
    assert_eq!(results["profile"]["n"], 9);
    assert!(results["profile"]["pair"].is_string());

    let domain = DomainId::new(4).unwrap();
    let mut slots = *b.row(domain).slots();
    slots[2] = None;
    b.set_row(domain, Row::new(slots));
    let view = as_json(&to_results(&a, &b).view());
    let results = &view["results"];
    assert_eq!(results["individual"]["a"]["mean"], "8.17");
    assert_eq!(results["profile"]["n"], 8);
    assert_eq!(results["profile"]["pair"], Value::Null);
    assert_eq!(results["profile"]["a"], Value::Null);
    // Neither midpoint exists, so a report cannot be offered.
    assert_eq!(view["canExport"], false);
}

#[test]
fn an_entirely_blank_session_completes_without_values() {
    let blank = Answers::default();
    let mut session = Session::new();
    session.begin(session.revision()).unwrap();
    let review = as_json(&take_turn(&mut session, &blank));
    assert_eq!(review["phase"], "ReviewA");
    assert_eq!(review["summary"]["completeCount"], 0);
    assert_eq!(review["summary"]["average"], Value::Null);
    assert_eq!(review["summary"]["topics"][0], "blank");

    let mut session = to_results(&blank, &blank);
    let view = as_json(&session.view());
    assert_eq!(view["results"]["profile"]["n"], 0);
    assert_eq!(view["canExport"], false);
    assert_eq!(
        session.propose_export(session.revision()).unwrap_err(),
        Error::WrongPhase
    );
}

#[test]
fn explicit_zero_and_ten_are_answers_not_blanks() {
    let zero = Row::from_values([Some(0); 6]).unwrap();
    let ten = Row::from_values([Some(10); 6]).unwrap();
    let a = Answers::new([zero; 12]);
    let b = Answers::new([ten; 12]);
    let view = as_json(&to_results(&a, &b).view());
    assert_eq!(view["results"]["individual"]["a"]["mean"], "0.00");
    assert_eq!(view["results"]["individual"]["b"]["mean"], "10.00");
    assert_eq!(view["results"]["profile"]["pair"], "5.00");
    assert_eq!(view["results"]["profile"]["meanDomainGap"], "10.00");
}

// ----- private turns -------------------------------------------------------

#[test]
fn consent_needs_both_confirmations_and_declining_ends() {
    let mut session = Session::new();
    session.begin(session.revision()).unwrap();
    let revision = session.revision();
    assert_eq!(
        session.participate(revision, true, false).unwrap_err(),
        Error::InvalidInput
    );
    assert_eq!(
        session.participate(revision, false, true).unwrap_err(),
        Error::InvalidInput
    );
    assert_eq!(
        session.revision(),
        revision,
        "a rejected command changes nothing"
    );
    assert_eq!(session.decline(revision).unwrap().phase(), "Ended");
}

#[test]
fn review_reports_only_the_active_persons_coverage() {
    let (a, _) = fictional();
    let mut partial = a.clone();
    partial.set_row(DomainId::new(7).unwrap(), Row::BLANK);
    let mut slots = *partial.row(DomainId::new(11).unwrap()).slots();
    slots[1] = None;
    partial.set_row(DomainId::new(11).unwrap(), Row::new(slots));

    let mut session = Session::new();
    session.begin(session.revision()).unwrap();
    let review = as_json(&take_turn(&mut session, &partial));
    assert_eq!(review["summary"]["completeCount"], 10);
    assert_eq!(review["summary"]["minimumForAverage"], 9);
    assert!(review["summary"]["average"].is_string());
    assert_eq!(review["summary"]["topics"][6], "blank");
    assert_eq!(review["summary"]["topics"][10], "partial");
    assert_eq!(review["summary"]["topics"][0], "complete");
    // No rating crosses into the review projection.
    assert!(review.get("ratings").is_none());
}

#[test]
fn a_review_edit_restores_one_topic_and_returns_to_review() {
    let (a, _) = fictional();
    let mut session = Session::new();
    session.begin(session.revision()).unwrap();
    take_turn(&mut session, &a);
    let entry = session.reopen_domain(session.revision(), 5).unwrap();
    let json = as_json(&entry);
    assert_eq!(json["phase"], "EntryA");
    assert_eq!(json["domain"], 5);
    assert_eq!(json["returnToReview"], true);
    assert_eq!(json["ratings"], json!([9, 8, 7, 8, 8, 8]));

    let review = session
        .move_entry(MoveEntry {
            expected_revision: entry.revision(),
            from_domain: 5,
            ratings: Row::BLANK,
            destination: EntryTarget::Review,
        })
        .unwrap();
    let json = as_json(&review);
    assert_eq!(json["phase"], "ReviewA");
    assert_eq!(json["summary"]["completeCount"], 11);
    assert_eq!(json["summary"]["topics"][4], "blank");
}

#[test]
fn a_move_is_validated_before_the_row_is_replaced() {
    let mut session = Session::new();
    session.begin(session.revision()).unwrap();
    let entry = session.participate(session.revision(), true, true).unwrap();
    let nine = Row::from_values([Some(9); 6]).unwrap();
    let wrong_source = MoveEntry {
        expected_revision: entry.revision(),
        from_domain: 2,
        ratings: nine,
        destination: EntryTarget::Domain { id: 3 },
    };
    assert_eq!(
        session.move_entry(wrong_source).unwrap_err(),
        Error::InvalidInput
    );
    let bad_target = MoveEntry {
        expected_revision: entry.revision(),
        from_domain: 1,
        ratings: nine,
        destination: EntryTarget::Domain { id: 13 },
    };
    assert_eq!(
        session.move_entry(bad_target).unwrap_err(),
        Error::InvalidInput
    );
    // Still on topic 1 and still blank.
    let json = as_json(&session.view());
    assert_eq!(json["domain"], 1);
    assert_eq!(json["ratings"], json!([null, null, null, null, null, null]));
}

#[test]
fn stale_and_repeated_commands_are_rejected() {
    let mut session = Session::new();
    let first = session.revision();
    session.begin(first).unwrap();
    // A double activation replays the same revision.
    assert_eq!(session.begin(first).unwrap_err(), Error::StaleRevision);
    let entry = session.participate(session.revision(), true, true).unwrap();
    let request = MoveEntry {
        expected_revision: entry.revision(),
        from_domain: 1,
        ratings: Row::BLANK,
        destination: EntryTarget::Domain { id: 2 },
    };
    session.move_entry(request.clone()).unwrap();
    assert_eq!(
        session.move_entry(request).unwrap_err(),
        Error::StaleRevision
    );
    assert_eq!(as_json(&session.view())["domain"], 2);
}

#[test]
fn commands_outside_their_phase_are_rejected() {
    let mut session = Session::new();
    let r = session.revision();
    assert_eq!(session.finalize(r).unwrap_err(), Error::WrongPhase);
    assert_eq!(session.accept_handoff(r).unwrap_err(), Error::WrongPhase);
    assert_eq!(
        session.submit_reveal(r, true).unwrap_err(),
        Error::WrongPhase
    );
    assert_eq!(session.propose_export(r).unwrap_err(), Error::WrongPhase);
    assert_eq!(session.reopen_domain(r, 1).unwrap_err(), Error::WrongPhase);
    assert_eq!(session.restart(r).unwrap_err(), Error::WrongPhase);
    assert!(session.begin_save(r).is_err());

    session.begin(r).unwrap();
    session.participate(session.revision(), true, true).unwrap();
    let r = session.revision();
    // Report commands stay unavailable during a private turn.
    assert_eq!(session.propose_export(r).unwrap_err(), Error::WrongPhase);
    assert_eq!(session.cancel_export(r).unwrap_err(), Error::WrongPhase);
    assert_eq!(session.reopen_domain(r, 3).unwrap_err(), Error::WrongPhase);
    assert_eq!(session.begin(r).unwrap_err(), Error::WrongPhase);
}

// ----- the handoff boundary ------------------------------------------------

#[test]
fn the_handoff_projection_is_empty() {
    let (a, _) = fictional();
    let mut session = Session::new();
    session.begin(session.revision()).unwrap();
    take_turn(&mut session, &a);
    let handoff = as_json(&session.finalize(session.revision()).unwrap());
    let keys: Vec<&String> = handoff.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["phase", "revision"]);
    assert_eq!(handoff["phase"], "Handoff");
}

#[test]
fn nothing_from_a_is_reachable_during_bs_turn() {
    let (a, _) = fictional();
    let mut session = Session::new();
    session.begin(session.revision()).unwrap();
    take_turn(&mut session, &a);
    session.finalize(session.revision()).unwrap();

    // The first person cannot reopen their answers after the handoff.
    assert_eq!(
        session.reopen_domain(session.revision(), 1).unwrap_err(),
        Error::WrongPhase
    );

    let consent = as_json(&session.accept_handoff(session.revision()).unwrap());
    assert_eq!(consent.as_object().unwrap().len(), 2);

    let blank = json!([null, null, null, null, null, null]);
    let mut view = session.participate(session.revision(), true, true).unwrap();
    for id in 1..=12u8 {
        let json = as_json(&view);
        assert_eq!(json["phase"], "EntryB");
        assert_eq!(json["ratings"], blank, "topic {id} must start blank for B");
        let destination = if id < 12 {
            EntryTarget::Domain { id: id + 1 }
        } else {
            EntryTarget::Review
        };
        view = session
            .move_entry(MoveEntry {
                expected_revision: view.revision(),
                from_domain: id,
                ratings: Row::BLANK,
                destination,
            })
            .unwrap();
    }
    let review = as_json(&view);
    assert_eq!(review["phase"], "ReviewB");
    assert_eq!(review["summary"]["completeCount"], 0);
    // Reopening during B's review restores B's own row, never A's.
    let reopened = as_json(&session.reopen_domain(session.revision(), 1).unwrap());
    assert_eq!(reopened["phase"], "EntryB");
    assert_eq!(reopened["ratings"], blank);
}

// ----- mutual reveal -------------------------------------------------------

#[test]
fn reveal_needs_two_approvals_in_all_four_combinations() {
    let (a, b) = fictional();
    for (first, second, expected) in [
        (true, true, "Results"),
        (true, false, "Ended"),
        (false, true, "Ended"),
        (false, false, "Ended"),
    ] {
        let mut session = to_reveal(&a, &b);
        let view = reveal(&mut session, first, second);
        assert_eq!(view.phase(), expected, "votes {first}/{second}");
        if expected == "Ended" {
            // The end screen gives no reason and no side indicator.
            assert_eq!(as_json(&view).as_object().unwrap().len(), 2);
        }
    }
}

#[test]
fn the_first_reveal_decision_leads_to_the_same_neutral_screen() {
    let (a, b) = fictional();
    let mut yes = to_reveal(&a, &b);
    let mut no = to_reveal(&a, &b);
    let decide = as_json(&yes.view());
    assert_eq!(decide["step"], "decide");
    assert_eq!(decide["partner"], "B");

    let after_yes = as_json(&yes.submit_reveal(yes.revision(), true).unwrap());
    let after_no = as_json(&no.submit_reveal(no.revision(), false).unwrap());
    assert_eq!(after_yes, after_no);
    assert_eq!(after_yes["step"], "pass");
    assert_eq!(after_yes["partner"], "A");

    // The next voter sees no earlier decision either.
    let second_yes = as_json(&yes.accept_handoff(yes.revision()).unwrap());
    let second_no = as_json(&no.accept_handoff(no.revision()).unwrap());
    assert_eq!(second_yes, second_no);
    assert_eq!(second_yes["partner"], "A");
    assert_eq!(second_yes.as_object().unwrap().len(), 4);
}

#[test]
fn a_refused_reveal_computes_and_keeps_nothing() {
    let (a, b) = fictional();
    let mut session = to_reveal(&a, &b);
    reveal(&mut session, true, false);
    let welcome = session.restart(session.revision()).unwrap();
    assert_eq!(welcome.phase(), "Welcome");
    session.begin(session.revision()).unwrap();
    let entry = as_json(&session.participate(session.revision(), true, true).unwrap());
    assert_eq!(
        entry["ratings"],
        json!([null, null, null, null, null, null])
    );
}

// ----- optional report -----------------------------------------------------

#[test]
fn a_report_attempt_starts_minimal_with_every_extra_off() {
    let (a, b) = fictional();
    let mut session = to_results(&a, &b);
    let view = as_json(&session.propose_export(session.revision()).unwrap());
    let export = &view["export"];
    assert_eq!(export["step"], "propose");
    assert_eq!(export["proposal"]["partnerAverages"], false);
    assert_eq!(export["proposal"]["domains"], json!([]));
    assert_eq!(export["proposal"]["destination"], Value::Null);
    assert_eq!(export["eligibleDomains"].as_array().unwrap().len(), 12);
    assert_eq!(export["preview"]["cards"][0]["value"], "8.33");
    assert_eq!(export["preview"]["partner"], Value::Null);
    // Votes cannot start before a destination is settled.
    assert_eq!(
        session.freeze_proposal(session.revision()).unwrap_err(),
        Error::InvalidInput
    );
}

#[test]
fn scope_rows_are_normalised_and_checked() {
    let (a, mut b) = fictional();
    b.set_row(DomainId::new(5).unwrap(), Row::BLANK);
    let mut session = to_results(&a, &b);
    session.propose_export(session.revision()).unwrap();
    let r = session.revision();
    assert_eq!(
        session
            .set_export_scope(r, false, vec![5], Paper::A4)
            .unwrap_err(),
        Error::InvalidInput
    );
    assert_eq!(
        session
            .set_export_scope(r, false, vec![13], Paper::A4)
            .unwrap_err(),
        Error::InvalidInput
    );
    let view = as_json(
        &session
            .set_export_scope(r, true, vec![12, 2, 2], Paper::A4)
            .unwrap(),
    );
    assert_eq!(view["export"]["proposal"]["domains"], json!([2, 12]));
    assert_eq!(view["export"]["proposal"]["paper"], "A4");
    assert_eq!(
        view["export"]["eligibleDomains"].as_array().unwrap().len(),
        11
    );
    assert_eq!(
        view["export"]["preview"]["comparisons"]["rows"][1][0],
        "Sharing my inner life"
    );
}

#[test]
fn export_needs_two_matching_approvals_in_all_four_combinations() {
    let (a, b) = fictional();
    for (first, second, saved) in [
        (true, true, true),
        (true, false, false),
        (false, true, false),
        (false, false, false),
    ] {
        let mut session = to_results(&a, &b);
        to_export_votes(&mut session, true, &[2, 12]);
        let vote = |yes: bool| {
            if yes {
                approve(true, &[2, 12])
            } else {
                decline()
            }
        };
        let view = as_json(&export_votes(&mut session, vote(first), vote(second)));
        if saved {
            assert_eq!(view["export"]["step"], "ready");
            assert_eq!(
                view["export"]["proposal"]["destination"]["fileName"],
                "Summary.pdf"
            );
        } else {
            assert_eq!(view["phase"], "Results");
            assert_eq!(view["notice"], "noPdfSaved");
        }
    }
}

#[test]
fn an_unacknowledged_extra_cancels_the_attempt() {
    let (a, b) = fictional();
    for partial in [
        approve(false, &[2, 12]),
        approve(true, &[2]),
        approve(true, &[2, 12, 3]),
    ] {
        let mut session = to_results(&a, &b);
        to_export_votes(&mut session, true, &[2, 12]);
        let view = as_json(&export_votes(
            &mut session,
            approve(true, &[2, 12]),
            partial,
        ));
        assert_eq!(view["phase"], "Results");
        assert_eq!(view["notice"], "noPdfSaved");
    }
}

#[test]
fn the_first_export_decision_leads_to_the_same_neutral_screen() {
    let (a, b) = fictional();
    let mut yes = to_results(&a, &b);
    let mut no = to_results(&a, &b);
    for session in [&mut yes, &mut no] {
        to_export_votes(session, false, &[]);
        let pass = as_json(&session.view());
        assert_eq!(pass["export"], json!({ "step": "pass", "partner": "A" }));
        session.accept_handoff(session.revision()).unwrap();
    }
    let after_yes = as_json(
        &yes.submit_export_vote(yes.revision(), approve(false, &[]))
            .unwrap(),
    );
    let after_no = as_json(&no.submit_export_vote(no.revision(), decline()).unwrap());
    assert_eq!(after_yes, after_no);
    assert_eq!(
        after_yes["export"],
        json!({ "step": "pass", "partner": "B" })
    );
    // Cancelling is not offered from a private step. A person declines by vote.
    assert_eq!(
        yes.cancel_export(yes.revision()).unwrap_err(),
        Error::WrongPhase
    );
}

#[test]
fn approvals_are_consumed_by_one_save() {
    let (a, b) = fictional();
    let mut session = to_results(&a, &b);
    to_export_votes(&mut session, true, &[2, 12]);
    export_votes(
        &mut session,
        approve(true, &[2, 12]),
        approve(true, &[2, 12]),
    );

    let ticket = session.begin_save(session.revision()).unwrap();
    assert_eq!(ticket.file_name, "Summary.pdf");
    assert!(ticket.report.partner.is_some());
    assert_eq!(ticket.report.comparisons.as_ref().unwrap().rows.len(), 2);
    assert_eq!(
        as_json(&session.view())["export"],
        json!({ "step": "saving", "cancellable": true })
    );
    // A duplicate click cannot obtain a second ticket.
    assert!(session.begin_save(session.revision()).is_err());

    session.commit_save(ticket.attempt).unwrap();
    assert_eq!(as_json(&session.view())["export"]["cancellable"], false);
    let view = as_json(&session.finish_save(ticket.attempt, SaveOutcome::Saved));
    assert_eq!(view["phase"], "Results");
    assert_eq!(view["notice"], "pdfSaved");
    // Repeating export requires a new decision.
    assert!(session.begin_save(session.revision()).is_err());
    assert!(session.commit_save(ticket.attempt).is_err());
}

#[test]
fn cancelling_while_preparing_stops_the_write() {
    let (a, b) = fictional();
    let mut session = to_results(&a, &b);
    to_export_votes(&mut session, false, &[]);
    export_votes(&mut session, approve(false, &[]), approve(false, &[]));
    let ticket = session.begin_save(session.revision()).unwrap();
    let view = as_json(&session.cancel_export(session.revision()).unwrap());
    assert_eq!(view["notice"], "noPdfSaved");
    assert_eq!(
        session.commit_save(ticket.attempt).unwrap_err(),
        Error::Cancelled
    );
    // A late completion for the dead attempt changes nothing.
    let after = as_json(&session.finish_save(ticket.attempt, SaveOutcome::Saved));
    assert_eq!(after["notice"], "noPdfSaved");
}

#[test]
fn a_failed_save_never_claims_success_and_cannot_be_retried() {
    let (a, b) = fictional();
    for (outcome, notice) in [
        (SaveOutcome::Failed, "saveFailed"),
        (SaveOutcome::FailedMaybePartial, "saveMayBePartial"),
    ] {
        let mut session = to_results(&a, &b);
        to_export_votes(&mut session, false, &[]);
        export_votes(&mut session, approve(false, &[]), approve(false, &[]));
        let ticket = session.begin_save(session.revision()).unwrap();
        session.commit_save(ticket.attempt).unwrap();
        let view = as_json(&session.finish_save(ticket.attempt, outcome));
        assert_eq!(view["notice"], notice);
        assert!(session.begin_save(session.revision()).is_err());
    }
}

#[test]
fn a_stale_destination_callback_is_rejected() {
    let (a, b) = fictional();
    let mut session = to_results(&a, &b);
    session.propose_export(session.revision()).unwrap();
    let before = session.revision();
    session
        .set_export_scope(before, true, vec![], Paper::Letter)
        .unwrap();
    assert_eq!(
        session
            .set_destination(before, "C:\\Old".into(), "Summary.pdf".into())
            .unwrap_err(),
        Error::StaleRevision
    );
    session.cancel_export(session.revision()).unwrap();
    assert_eq!(
        session
            .set_destination(session.revision(), "C:\\Late".into(), "Summary.pdf".into())
            .unwrap_err(),
        Error::WrongPhase
    );
}

#[test]
fn each_attempt_has_its_own_number() {
    let (a, b) = fictional();
    let mut session = to_results(&a, &b);
    session.propose_export(session.revision()).unwrap();
    let first = session.export_attempt().unwrap();
    session.cancel_export(session.revision()).unwrap();
    assert_eq!(session.export_attempt(), None);
    session.propose_export(session.revision()).unwrap();
    assert!(session.export_attempt().unwrap() > first);
    // The new attempt starts minimal again.
    assert_eq!(
        as_json(&session.view())["export"]["proposal"]["partnerAverages"],
        false
    );
}

// ----- ending --------------------------------------------------------------

#[test]
fn end_works_from_every_phase_and_leaves_nothing() {
    let (a, b) = fictional();
    let mut stops: Vec<Session> = Vec::new();

    let mut s = Session::new();
    stops.push(Session::new());
    s.begin(s.revision()).unwrap();
    let mut consent = Session::new();
    consent.begin(consent.revision()).unwrap();
    stops.push(consent);
    take_turn(&mut s, &a);
    let mut review = Session::new();
    review.begin(review.revision()).unwrap();
    take_turn(&mut review, &a);
    stops.push(review);
    stops.push(to_reveal(&a, &b));
    stops.push(to_results(&a, &b));
    let mut export = to_results(&a, &b);
    to_export_votes(&mut export, true, &[1]);
    stops.push(export);
    let mut saving = to_results(&a, &b);
    to_export_votes(&mut saving, false, &[]);
    export_votes(&mut saving, approve(false, &[]), approve(false, &[]));
    saving.begin_save(saving.revision()).unwrap();
    stops.push(saving);

    for mut session in stops {
        let before = session.revision();
        let ended = session.end();
        assert_eq!(ended.phase(), "Ended");
        assert!(ended.revision() > before);
        assert_eq!(as_json(&ended).as_object().unwrap().len(), 2);
        // Ending twice is harmless.
        assert_eq!(session.end().revision(), ended.revision());
        assert_eq!(session.export_attempt(), None);

        session.restart(session.revision()).unwrap();
        session.begin(session.revision()).unwrap();
        let entry = as_json(&session.participate(session.revision(), true, true).unwrap());
        assert_eq!(
            entry["ratings"],
            json!([null, null, null, null, null, null])
        );
    }
}

#[test]
fn a_reload_discards_the_session() {
    let (a, b) = fictional();
    let mut session = to_results(&a, &b);
    let before = session.revision();
    let welcome = session.boot();
    assert_eq!(welcome.phase(), "Welcome");
    assert!(
        welcome.revision() > before,
        "the revision never goes backwards"
    );
    assert_eq!(
        session.propose_export(session.revision()).unwrap_err(),
        Error::WrongPhase
    );
}

// ----- transport -----------------------------------------------------------

#[test]
fn commands_deserialize_from_the_documented_shapes() {
    let mut session = Session::new();
    let run = |session: &mut Session, value: Value| -> Result<Value, Error> {
        let command: Command = serde_json::from_value(value).expect("command shape");
        session.dispatch(command).map(|view| as_json(&view))
    };
    let view = run(&mut session, json!({ "cmd": "boot" })).unwrap();
    let view = run(
        &mut session,
        json!({ "cmd": "begin", "expectedRevision": view["revision"] }),
    )
    .unwrap();
    let view = run(
        &mut session,
        json!({ "cmd": "participate", "expectedRevision": view["revision"], "adult": true, "voluntary": true }),
    )
    .unwrap();
    let view = run(
        &mut session,
        json!({ "cmd": "move_entry", "request": {
            "expectedRevision": view["revision"],
            "fromDomain": 1,
            "ratings": [7, 6, 7, 9, null, null],
            "destination": { "kind": "domain", "id": 2 }
        }}),
    )
    .unwrap();
    assert_eq!(view["phase"], "EntryA");
    assert_eq!(view["domain"], 2);
    let stale = run(
        &mut session,
        json!({ "cmd": "finalize", "expectedRevision": 1 }),
    );
    assert_eq!(stale.unwrap_err(), Error::StaleRevision);
    assert_eq!(
        run(&mut session, json!({ "cmd": "end" })).unwrap()["phase"],
        "Ended"
    );
}

#[test]
fn malformed_commands_never_reach_the_session() {
    let bad = [
        json!({ "cmd": "move_entry", "request": {
            "expectedRevision": 1, "fromDomain": 1, "ratings": [11, 0, 0, null, null, null],
            "destination": { "kind": "review" } }}),
        json!({ "cmd": "move_entry", "request": {
            "expectedRevision": 1, "fromDomain": 1, "ratings": [1, 2, 3, null, null],
            "destination": { "kind": "review" } }}),
        json!({ "cmd": "move_entry", "request": {
            "expectedRevision": 1, "fromDomain": 1, "ratings": [1, 2, 3, null, null, null],
            "destination": { "kind": "review" }, "partner": "A" }}),
        json!({ "cmd": "begin", "expectedRevision": 1, "partner": "B" }),
        json!({ "cmd": "read_session" }),
        json!({ "cmd": "set_destination", "expectedRevision": 1, "displayPath": "C:\\x", "fileName": "y.pdf" }),
    ];
    for value in bad {
        assert!(
            serde_json::from_value::<Command>(value.clone()).is_err(),
            "accepted {value}"
        );
    }
}

#[test]
fn errors_serialize_as_codes_only() {
    assert_eq!(
        serde_json::to_value(Error::StaleRevision).unwrap(),
        json!({ "code": "StaleRevision" })
    );
    assert_eq!(
        serde_json::to_value(Error::WriteFailed).unwrap(),
        json!({ "code": "WriteFailed" })
    );
}

#[test]
fn debug_output_never_shows_content() {
    let (a, b) = fictional();
    let session = to_results(&a, &b);
    let text = format!("{session:?} {:?}", session.view());
    assert!(text.contains("Results"));
    assert!(!text.contains("8."), "debug output leaked a score: {text}");
}
