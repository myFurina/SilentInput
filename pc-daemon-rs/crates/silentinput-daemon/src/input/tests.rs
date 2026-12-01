use super::*;

#[test]
fn touchpad_mt_state_tracks_multi_finger_lifecycle_and_release() {
    let mut state = TouchpadMtState::default();

    // 1. Primary finger down -> slot 0, tid 1, BTN_TOUCH=1, BTN_TOOL_FINGER=1, ABS_X/Y
    let ev1 = state.apply_frame(
        10,
        &[TouchContact {
            pointer_id: 7,
            x: 4000,
            y: 3500,
        }],
    );
    assert!(ev1.iter().any(|e| e.event_type() == EventType::ABSOLUTE
        && e.code() == AbsoluteAxisType::ABS_MT_SLOT.0
        && e.value() == 0));
    assert!(ev1.iter().any(|e| e.event_type() == EventType::ABSOLUTE
        && e.code() == AbsoluteAxisType::ABS_MT_TRACKING_ID.0
        && e.value() == 1));
    assert!(ev1.iter().any(|e| e.event_type() == EventType::KEY
        && e.code() == Key::BTN_TOUCH.code()
        && e.value() == 1));
    assert!(ev1.iter().any(|e| e.event_type() == EventType::KEY
        && e.code() == Key::BTN_TOOL_FINGER.code()
        && e.value() == 1));
    assert!(ev1.iter().any(|e| e.event_type() == EventType::ABSOLUTE
        && e.code() == AbsoluteAxisType::ABS_X.0
        && e.value() == 4000));

    // 2. Second finger added -> slot 1, tid 2, FINGER=0, DOUBLETAP=1
    let ev2 = state.apply_frame(
        10,
        &[
            TouchContact {
                pointer_id: 7,
                x: 4050,
                y: 3500,
            },
            TouchContact {
                pointer_id: 9,
                x: 4500,
                y: 3600,
            },
        ],
    );
    assert!(ev2.iter().any(|e| e.event_type() == EventType::ABSOLUTE
        && e.code() == AbsoluteAxisType::ABS_MT_SLOT.0
        && e.value() == 1));
    assert!(ev2.iter().any(|e| e.event_type() == EventType::ABSOLUTE
        && e.code() == AbsoluteAxisType::ABS_MT_TRACKING_ID.0
        && e.value() == 2));
    assert!(ev2.iter().any(|e| e.event_type() == EventType::KEY
        && e.code() == Key::BTN_TOOL_FINGER.code()
        && e.value() == 0));
    assert!(ev2.iter().any(|e| e.event_type() == EventType::KEY
        && e.code() == Key::BTN_TOOL_DOUBLETAP.code()
        && e.value() == 1));

    // 3. First finger lifts -> slot 0 tracking_id = -1, DOUBLETAP=0, FINGER=1
    let ev3 = state.apply_frame(
        10,
        &[TouchContact {
            pointer_id: 9,
            x: 4500,
            y: 3600,
        }],
    );
    assert!(ev3.iter().any(|e| e.event_type() == EventType::ABSOLUTE
        && e.code() == AbsoluteAxisType::ABS_MT_SLOT.0
        && e.value() == 0));
    assert!(ev3.iter().any(|e| e.event_type() == EventType::ABSOLUTE
        && e.code() == AbsoluteAxisType::ABS_MT_TRACKING_ID.0
        && e.value() == -1));
    assert!(ev3.iter().any(|e| e.event_type() == EventType::KEY
        && e.code() == Key::BTN_TOOL_DOUBLETAP.code()
        && e.value() == 0));
    assert!(ev3.iter().any(|e| e.event_type() == EventType::KEY
        && e.code() == Key::BTN_TOOL_FINGER.code()
        && e.value() == 1));

    // 4. Different connection release does NOT lift owner conn=10
    assert!(state.release_connection(99).is_empty());

    // 5. Owner connection release lifts remaining slot 1, FINGER=0, BTN_TOUCH=0
    let ev_rel = state.release_connection(10);
    assert!(ev_rel.iter().any(|e| e.event_type() == EventType::ABSOLUTE
        && e.code() == AbsoluteAxisType::ABS_MT_TRACKING_ID.0
        && e.value() == -1));
    assert!(ev_rel.iter().any(|e| e.event_type() == EventType::KEY
        && e.code() == Key::BTN_TOOL_FINGER.code()
        && e.value() == 0));
    assert!(ev_rel.iter().any(|e| e.event_type() == EventType::KEY
        && e.code() == Key::BTN_TOUCH.code()
        && e.value() == 0));
}

