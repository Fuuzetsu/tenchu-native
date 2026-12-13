use tenchu_core::ids::*;

pub(super) const MAIN: &[i16] = &[
    MOT_ATTACK,
    MOT_ATTACK_SLASH2,
    MOT_ATTACK_SLASH3,
    MOT_ATTACK_SLASH4,
    MOT_UNARMED_FINISH,
];
pub(super) const LEFT_RIGHT: &[i16] = &[MOT_ATTACK_LEFT1, MOT_ATTACK_LEFT2_RIGHT];
pub(super) const RIGHT_LEFT: &[i16] = &[MOT_ATTACK_RIGHT1, MOT_ATTACK_RIGHT2_LEFT];

pub(super) const COMBAT: &[(&str, &[i16])] = &[
    ("Fighting stance", &[MOT_ENGAGE_STANCE]),
    ("Main combo", MAIN),
    ("Left + Square → Right + Square", LEFT_RIGHT),
    ("Right + Square → Left + Square", RIGHT_LEFT),
    ("Down + Square · back special", &[MOT_ATTACK_LUNGE_BACK]),
    ("Forward, forward + Square", &[MOT_ATTACK_LUNGE]),
    ("Crouch + Square", &[MOT_ATTACK_CROUCH]),
    ("Jump + Square", &[MOT_ATTACK_DIVE, MOT_ATTACK_DIVE_LAND]),
    ("Guard", &[MOT_ENGAGE_GUARD]),
];

pub(super) const HITS: &[(i16, &str)] = &[
    (MOT_ATTACK, "Main · first hit"),
    (MOT_ATTACK_SLASH2, "Main · second hit"),
    (MOT_ATTACK_SLASH2_RIGHT, "Main · second hit right"),
    (MOT_ATTACK_SLASH2_LEFT, "Main · second hit left"),
    (MOT_ATTACK_SLASH3, "Main · third hit"),
    (MOT_ATTACK_SLASH4, "Main · fourth hit"),
    (MOT_UNARMED_FINISH, "Main · finisher"),
    (MOT_ATTACK_LEFT1, "Left · first hit"),
    (MOT_ATTACK_LEFT2, "Left → left"),
    (MOT_ATTACK_LEFT2_RIGHT, "Left → right"),
    (MOT_ATTACK_RIGHT1, "Right · first hit"),
    (MOT_ATTACK_RIGHT2, "Right → right"),
    (MOT_ATTACK_RIGHT2_LEFT, "Right → left"),
    (MOT_ATTACK_BACK, "Rear attack"),
    (MOT_ATTACK_DIVE, "Aerial strike"),
    (MOT_ATTACK_DIVE_LAND, "Aerial landing"),
];

pub(super) const MOVEMENT: &[(i16, &str)] = &[
    (MOT_ENGAGE, "Guard reaction"),
    (MOT_ENGAGE_TURN_L, "Turn left in stance"),
    (MOT_ENGAGE_TURN_R, "Turn right in stance"),
    (MOT_CHASE, "Advance"),
    (MOT_CHASE_BACK, "Retreat"),
    (MOT_CHASE_DASH_FWD, "Dash forward"),
    (MOT_CHASE_DASH_BACK, "Dash back"),
    (MOT_CHASE_DASH_LEFT, "Dash left"),
    (MOT_CHASE_DASH_RIGHT, "Dash right"),
    (MOT_NORMAL, "Idle"),
    (MOT_NORMAL_TURN_L, "Turn left"),
    (MOT_NORMAL_TURN_R, "Turn right"),
    (MOT_MOVE, "Move forward"),
    (MOT_MOVE_BACK, "Move back"),
    (MOT_STATE_DRAW, "Draw"),
    (MOT_STATE_SHEATHE, "Sheathe"),
];

pub(super) const CROUCH: &[(i16, &str)] = &[
    (MOT_SQUAT, "Crouch"),
    (MOT_SQUAT_WALK_F, "Crouch forward"),
    (MOT_SQUAT_WALK_B, "Crouch back"),
    (MOT_SQUAT_WALK_L, "Crouch left"),
    (MOT_SQUAT_WALK_R, "Crouch right"),
    (MOT_SQUAT_ROLL_F, "Roll forward"),
    (MOT_SQUAT_ROLL_B, "Roll back"),
    (MOT_SQUAT_ROLL_L, "Roll left"),
    (MOT_SQUAT_ROLL_R, "Roll right"),
    (MOT_SQUAT_BACKFLIP, "Crouching backflip"),
    (MOT_STICKON, "Against wall"),
    (MOT_STICKON_SLIDE_L, "Slide left"),
    (MOT_STICKON_SLIDE_R, "Slide right"),
];

pub(super) const JUMPS: &[(i16, &str)] = &[
    (MOT_JUMP, "Jump"),
    (MOT_JUMP_FORWARD, "Jump forward"),
    (MOT_JUMP_BACK, "Jump back"),
    (MOT_JUMP_LEFT, "Jump left"),
    (MOT_JUMP_RIGHT, "Jump right"),
    (MOT_JUMP_WALLKICK, "Wall kick"),
    (MOT_JUMP_RUN, "Running jump"),
    (MOT_JUMP_FLIP, "Somersault"),
];
