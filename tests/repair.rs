use lau_room_native::*;
use std::collections::HashMap;

#[test]
fn budget_is_spent_inside_one_session() {
    let mut room = RoomNative::new("Lab", RoomRole::Science);
    room.energy_budget = 10.0;
    let _ = room.beam_in("a");
    let ok = (0..1000)
        .filter(|_| room.execute("x", &HashMap::new()).success)
        .count();
    assert_eq!(ok, 10);
    assert_eq!(room.status().energy_remaining, 0.0);
    let _ = room.beam_out("a", "done");
    assert_eq!(room.status().energy_remaining, 0.0);
}

#[test]
fn occupied_room_keeps_its_specialist() {
    let mut room = RoomNative::new("Lab", RoomRole::Science);
    let _ = room.beam_in("a");
    let _ = room.beam_in("b");
    assert_eq!(room.status().current_specialist.as_deref(), Some("a"));
}

#[test]
fn only_the_occupant_can_beam_out() {
    let mut room = RoomNative::new("Lab", RoomRole::Science);
    let _ = room.beam_in("a");
    let _ = room.beam_out("someone_else", "no");
    assert!(room.is_occupied());
    assert!(room.baton.is_none());
}

#[test]
fn unusable_budget_runs_nothing() {
    for budget in [f64::NAN, f64::INFINITY] {
        let mut room = RoomNative::new("Lab", RoomRole::Science);
        room.energy_budget = budget;
        let _ = room.beam_in("a");
        assert!(!room.execute("x", &HashMap::new()).success, "{budget}");
    }
}

#[test]
fn default_displays_claim_nothing() {
    for role in [
        RoomRole::Engineering,
        RoomRole::Bridge,
        RoomRole::Security,
        RoomRole::Navigation,
    ] {
        for c in RoomNative::new("r", role).controls {
            if let ControlType::Display(s) = c.control_type {
                assert!(s.starts_with("No "), "{s}");
            }
        }
    }
}
