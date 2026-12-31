use super::*;
use navigate::unique;

#[test]
fn match_complete_fields_and_reject_collisions() {
    let row = json!({"name":"garden, Text Channel, Acorn, PUBLIC","role":"list item","ref":"a"});
    let target = Target::Channel("Acorn", "garden");
    assert_eq!(
        unique(&[row.clone(), row.clone()], &target),
        Err("ambiguous_destination")
    );
    assert_eq!(
        unique(
            std::slice::from_ref(&row),
            &Target::Channel("Oak", "garden")
        ),
        Err("no_match")
    );
    assert_eq!(unique(&[row], &target), Ok("a"));
    assert!(Target::Dm("Finch").matches("Finch, User, finch42"));
    assert!(!Target::Dm("Fin").matches("Finch, User, finch42"));
    assert!(Target::Server("Acorn").matches("Acorn, Server"));
    assert!(Target::Channel("Acorn", "Tools").matches("Tools, Thread, Acorn, General, garden"));
}

#[test]
fn bulk_message_is_literal_and_bounded() {
    assert!(message("Hello ☀\nline 2").is_ok());
    for invalid in ["", "   ", "a\0", "\t", &"a".repeat(2001)] {
        assert!(message(invalid).is_err());
    }
}

#[test]
fn do_not_guess_on_clipped_or_disabled_results() {
    for attr in ["name_truncated", "disabled"] {
        let mut row = json!({"name":"Acorn, Server","ref":"a","role":"list item"});
        if attr == "disabled" {
            row["enabled"] = json!(false)
        } else {
            row[attr] = json!(true)
        }
        assert!(unique(&[row], &Target::Server("Acorn")).is_err());
    }
}

#[test]
fn message_list_requires_a_unique_label() {
    let options = ["Messages in garden", "Messages in tools"];
    assert!(tree::choose(&options, None).is_err());
    assert_eq!(tree::choose(&options, Some("tools")), Ok(1));
    assert!(tree::choose(&options, Some("tool")).is_err());
}
#[test]
fn draft_readback_preserves_real_text() {
    assert_eq!(tree::plain("\u{feff}\n", false), Ok(""));
    assert_eq!(tree::plain(" hello ", true), Ok(" hello "));
    assert!(tree::plain("hidden", false).is_err());
    assert!(tree::plain("\u{fffc}", true).is_err());
}

#[test]
fn require_one_real_composer_even_for_direct_dispatch() {
    let entry = json!({"role":"entry","name":"Message #garden","enabled":true,"focused":true});
    assert!(send::composer(&json!({"controls":[entry]})).is_ok());
    for page in [
        json!({"controls":[{"role":"button","name":"Message #garden","focused":true}]}),
        json!({"controls":[entry,entry]}),
        json!({"controls":[entry],"next_offset":"64:0"}),
    ] {
        assert!(send::composer(&page).is_err());
    }
}

#[test]
fn desktop_is_explicit_per_request() {
    assert_eq!(Desktop::parse("human"), Ok(Desktop::Human));
    assert_eq!(Desktop::parse("agent"), Ok(Desktop::Agent));
    assert!(Desktop::parse("").is_err());
    let spec: Value = serde_json::from_str(include_str!("../plugin.json")).unwrap();
    assert_eq!(spec["desktop"], true);
    for command in spec["commands"].as_object().unwrap().values() {
        assert!(command["arguments"].get("desktop").is_none());
    }
}
#[test]
fn ignore_title_lookalikes_and_ambiguous_windows() {
    let row = json!({"window_class":"discord","ref":"target","minimized":false});
    let other = json!({"title":"Discord","window_class":"browser","ref":"wrong","minimized":false});
    assert!(human_window(&json!({"windows":[other]})).is_err());
    assert_eq!(human_window(&json!({"windows":[row,other]})), Ok("target"));
    assert!(human_window(&json!({"windows":[row,row]})).is_err());
    assert!(human_window(&json!({"windows":[row],"truncated":true})).is_err());
}

#[test]
fn switcher_focus_may_move_to_a_result_but_never_to_a_draft() {
    let result = json!({"controls":[{"focused":true,"role":"list item","name":"Acorn, Server"}]});
    assert!(desktop::key_target(&result, "Quick Switcher", true));
    assert!(!desktop::key_target(&result, "Quick Switcher", false));
    assert!(!desktop::key_target(&result, "Message #garden", true));
    let draft = json!({"controls":[{"focused":true,"role":"entry","name":"Message #garden"}]});
    assert!(desktop::key_target(&draft, "Message #garden", false));
    assert!(!desktop::key_target(&draft, "Quick Switcher", true));
}

#[test]
fn only_confirm_the_exact_focused_result_in_an_open_switcher() {
    let target = Target::Server("Acorn");
    let selected = json!({"focused":true,"role":"list item","name":"Acorn, Server","ref":"r"});
    assert!(navigate::confirm(&selected, &target));
    for changed in [
        json!({"role":"entry","focused":true,"name":"Acorn, Server"}),
        json!({"role":"list item","focused":true,"name":"Oak, Server"}),
        json!({"role":"list item","focused":false,"name":"Acorn, Server"}),
    ] {
        assert!(!navigate::confirm(&changed, &target));
    }
}
#[test]
fn private_enter_requires_a_matched_composer() {
    let steps = send::enter_steps("Message #garden");
    assert_eq!(steps[0]["role"], "focused");
    assert_eq!(steps[1], json!({"action":"read","target":"previous"}));
    assert_eq!(steps[2]["keys"], "Enter");
}
