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
fn shortcuts_are_data_not_arbitrary_chords() {
    assert_eq!(keys("Hi!").unwrap(), ["Shift+h", "i", "Shift+1"]);
    for invalid in ["", "a\nb", "\t", "🪶"] {
        assert!(keys(invalid).is_err());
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
    let row = json!({"name":"Messages in garden","native_role":"list","path":"0/2"});
    let other = json!({"name":"Messages in tools","native_role":"list","path":"0/3"});
    let mut clipped = row.clone();
    clipped["name_truncated"] = json!(true);
    assert!(messages::choose(&[clipped], Some("garden")).is_err());
    let options = [row, other];
    assert!(messages::choose(&options, None).is_err());
    assert_eq!(
        messages::choose(&options, Some("tools")).unwrap()["path"],
        "0/3"
    );
}
#[test]
fn draft_readback_preserves_real_text() {
    assert_eq!(send::draft(&json!({"text":"\u{feff}\n"})), Ok(""));
    assert_eq!(send::draft(&json!({"text":" hello "})), Ok(" hello "));
    for value in [
        json!({}),
        json!({"text":"\u{fffc}"}),
        json!({"text":"foo","truncated":true}),
    ] {
        assert!(send::draft(&value).is_err());
    }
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
