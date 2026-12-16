fn frames() -> LaserFrames {
    LaserFrames { kept: [LASER_NONE; LASER_KEPT], said: 0 }
}

#[test]
fn hand_moves_while_head_is_still() {
    let mut history = frames();
    let mut sample = LASER_NONE;
    for tick in 1..100 {
        sample.ms = tick * 12;
        sample.at[0] += 0.008;
        history.push(sample);
        let found = history.find(&sample.cam, sample.ms).unwrap();
        assert_eq!(found.behind, 0);
        assert_eq!(found.sample.at, sample.at);
    }
}

#[test]
fn head_turn_preserves_stereo_but_fast_hand_wins() {
    let mut history = frames();
    let old = LaserSample { ms: 100, ..LASER_NONE };
    history.push(old);
    let mut next = LaserSample { ms: 112, cam: [0.0,0.0,0.01,0.99995], ..old };
    next.along = cvr_camera::overlay_projection::rotate(old.along, [0.0,0.0,-0.01,0.99995]);
    history.push(next);
    assert_eq!(history.find(&old.cam,112).unwrap().behind, 1);
    next.ms = 124;
    next.along = [0.6,0.8,0.0];
    history.push(next);
    let found = history.find(&old.cam,124).unwrap();
    assert_eq!(found.behind,0);
    assert!(!found.exact);
    assert!(history.find(&old.cam,210).is_none());
    assert!(history.find(&old.cam,90).is_none());
}

#[test]
fn previous_wall_cannot_pull_dot_back_on_a_new_ray() {
    let depth = |hit| dot_distance([0.0;3], [0.0,1.0,0.0], hit, true, 20.0);
    assert_eq!(depth([0.0,1.0,0.0]), 1.0);
    assert_eq!(depth([0.0,8.0,0.0]), 8.0);
    assert_eq!(depth([0.6,1.0,0.0]), 20.0);
    assert_eq!(depth([0.0,-1.0,0.0]), 20.0);
}

#[test]
fn off_wheel_finger_does_not_mask_valid_ray() {
    for hand in 1..=2 {
        let mut out = [[0.0;4];8];
        let i = (hand-1)*4;
        out[i+1] = [0.6,0.5,0.4,1.0];
        for x in [1.2, 0.98, f32::NAN] {
            out[i] = [x,0.5,0.02,1.0];
            let p = wheel_hit(&out,hand).unwrap();
            assert!(p.beam && p.hand == hand);
        }
        out[i] = [0.54,0.5,0.02,1.0];
        assert!(!wheel_hit(&out,hand).unwrap().beam);
    }
}

#[test]
fn no_automatic_selection_when_tracking_drops() {
    let mut out = [[0.0;4];8];
    assert!(wheel_hit(&out, 2).is_none());
    assert!(wheel_hit(&out[..4], 1).is_none());
    out[1] = [0.4,0.5,0.45,1.0];
    assert_eq!(wheel_hit(&out, 2).unwrap().hand, 1);
}

#[test]
fn subtle_movement_must_win_over_an_older_camera_match() {
    use cvr_camera::overlay_projection::rotate;
    let head = [0.0, 0.0, 0.01, 0.99995];
    let inverse = [-head[0], -head[1], -head[2], head[3]];
    for (x, turn) in [(0.003f32, 0.0f32), (0.0, 0.005), (0.008, -0.012)] {
        let mut history = frames();
        let old = LaserSample { at:[0.2,0.5,-0.1], ms:100, ..LASER_NONE };
        history.push(old);
        let moved = LaserSample {
            at: rotate([0.2+x,0.5,-0.1], inverse),
            along: rotate([turn.sin(),turn.cos(),0.0],inverse),
            cam:head, ms:112, ..old
        };
        history.push(moved);
        let shown = history.find(&old.cam,112).unwrap();
        assert_eq!(shown.behind,0);
        assert_eq!(shown.sample.at,moved.at);
        assert_eq!(shown.sample.along,moved.along);
    }
}

#[test]
fn late_pose_timeout_and_rapid_direction_changes() {
    assert!(!late_laser_fresh(1,0));
    assert!(!late_laser_fresh(100,101));
    assert!(late_laser_fresh(116,100));
    assert!(!late_laser_fresh(136,100));
    let mut history = frames();
    history.said = u32::MAX - 2;
    for tick in 0..150u64 {
        let sign = if tick % 2 == 0 { 1.0 } else { -1.0 };
        let fresh = LaserSample {ms:100 + tick * 11, at:[0.21 * sign,0.4,0.0], along:[0.6 * sign,0.8,0.0], ..LASER_NONE};
        history.push(fresh);
        let left = history.find(&fresh.cam,fresh.ms).unwrap();
        let right = history.find(&fresh.cam,fresh.ms).unwrap();
        assert_eq!(left.sample.along,fresh.along);
        assert_eq!(right.sample,left.sample);
        assert_eq!(left.behind,0);
    }
}
