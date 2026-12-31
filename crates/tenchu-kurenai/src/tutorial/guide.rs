use super::{EXPLAIN, SELECTOR, Tutorial};
use crate::{input::Controls, menu::Guide};

const LESSONS: [&str; 8] = [
    "Basic controls",
    "Special movement",
    "Ninja tools",
    "Stealth kills",
    "Combat",
    "Camera",
    "Swimming",
    "Other techniques",
];

impl Tutorial {
    pub(crate) fn menu_quads(
        &self,
        english: Option<&mut Vec<crate::menu::Label>>,
    ) -> &[tenchu_assets::kurenai::ui::Quad] {
        use crate::menu::Label;
        // The selector and its reward prompt share the sliding doors.
        let Some(labels) = english.filter(|_| self.status & SELECTOR != 0 && self.quads.len() > 3)
        else {
            return self.quads();
        };
        if self.state == 6 {
            Label::prompt(
                labels,
                Guide::new(
                    "Resurrection unlocked for both ninjas",
                    &["Cross  Continue"],
                ),
            );
        } else {
            labels.push(Label::new("Training", 256., 25., 320., 12.));
            for (i, &name) in LESSONS.iter().enumerate() {
                let done = if self.progress.tutorial[i] == 1 {
                    "   /   Complete"
                } else {
                    ""
                };
                labels.push(Label::row(
                    format!("{}   {name}{done}", i + 1),
                    52. + 17. * i as f32,
                    i == self.lesson,
                ));
            }
            labels.push(Label::controls(&[
                "Up / Down  Choose",
                "Circle  Instructions",
                "Cross  Leave training",
            ]));
        }
        &self.quads[..3]
    }

    pub(crate) fn guide(
        &self,
        pad: Controls,
        key: impl Fn(&str) -> Option<String>,
    ) -> Option<Guide> {
        let name = LESSONS[self.lesson];
        let number = self.lesson + 1;
        if self.status & SELECTOR != 0 {
            return match self.state {
                6 => Some(Guide::new(
                    "Resurrection unlocked for both ninjas",
                    &["Cross  Continue"],
                )),
                10 => {
                    let done = if self.progress.tutorial[self.lesson] == 1 {
                        "   /   Complete"
                    } else {
                        ""
                    };
                    Some(Guide::new(
                        format!("Lesson {number}   /   {name}{done}"),
                        &[
                            "Up / Down  Choose",
                            "Circle  Instructions",
                            "Cross  Leave training",
                        ],
                    ))
                }
                _ => None,
            };
        }
        if self.playing() && self.status & super::REPLACING == 0 {
            let lesson = self.tables.lessons[self.lesson];
            // The strip pauses with its JP task. Only show the newest
            // message on fields where the player can finish the lesson.
            if !self
                .quads
                .iter()
                .any(|q| q.page == lesson.first + lesson.pages)
            {
                return None;
            }
            let row = (self.line + lesson.lines - 1) % lesson.lines;
            let controls: &[&str] = if number == 4 {
                &["Select  Reset guards", "Start  Finish lesson"]
            } else {
                &["Start  Finish lesson"]
            };
            return Some(Guide::new(practice(number, row, pad, key)?, controls));
        }
        if self.status & EXPLAIN != 0 && self.state == 2 {
            let pages = self.tables.lessons[self.lesson].pages;
            let current = self.page + 1;
            let controls: &[&str] = if current == pages {
                &["Circle  Practice", "Cross  Back", "Start  Practice"]
            } else {
                &["Circle  Next page", "Cross  Back", "Start  Practice"]
            };
            let mut guide = Guide::new(format!("{name}   /   Page {current} of {pages}"), controls);
            guide.objective = instruction(self.lesson + 1, current, pad, key);
            return Some(guide);
        }
        None
    }
}

fn buttons(pad: Controls, label: impl Fn(&str) -> String) -> [String; 8] {
    pad.mapping
        .buttons_by_action()
        .map(|i| label(Guide::BUTTONS[i]))
}

// Group the 20-pixel rows of each EXTRA.BIN strip into complete instructions.
// During play keep the bound key short so the tip fits above the character.
fn practice(
    lesson: usize,
    row: usize,
    pad: Controls,
    key: impl Fn(&str) -> Option<String>,
) -> Option<String> {
    let label = |name: &str| key(name).unwrap_or_else(|| name.to_owned());
    let [attack, guard, item, jump, crouch, lock, look, cycle] = buttons(pad, label);
    let engage = if pad.toggle_lock { "Press" } else { "Hold" };
    Some(match (lesson, row) {
        (1, 0..=1) => format!(
            "{} to move, {jump} to jump, {crouch} to crouch.",
            label("Left stick")
        ),
        (1, 2..=3) => format!("Press {jump} again in the air to jump farther."),
        (1, 4) => format!("Crouch and press {jump} to flip back."),
        (1, 5..=7) => format!("Move while crouching and press {jump} to roll."),
        (2, 0..=1) => format!("Hold {crouch} beside a wall to hug it."),
        (2, 2) => "Move sideways while hanging or hugging a wall.".into(),
        (2, 3..=4) => format!("{engage} {lock} to focus, then move sideways."),
        (2, 5..=6) => format!("Press {jump} while moving in focus to sidestep."),
        (2, 7..=8) => format!("Stand still in focus and press {jump} to flip forward."),
        (3, 0) => format!("Use {cycle} or the D-pad to choose a tool."),
        (3, 1) => format!("Press {item} to use the selected tool."),
        (3, 2..=3) => format!("Hold {item} to aim a ranged tool."),
        (3, 4..=6) => format!(
            "Aim with {} and release {item} to fire.",
            label("Left stick")
        ),
        (4, 0..=1) => format!("Press {attack} near an unaware guard for a stealth kill."),
        (4, 2..=3) => format!("Stand between two guards and press {attack} for a double kill."),
        (4, 4..=5) => "These guards ignore you during practice.".into(),
        (4, 6..=7) => "In a mission, stay out of sight or the guards will attack.".into(),
        (5, 0..=1) => format!("Press {attack} to attack or {guard} to guard."),
        (5, 2) => format!("{engage} {lock} to face a nearby enemy."),
        (5, 3..=4) => format!("Face an enemy, move toward them and press {guard} to throw."),
        (5, 5..=7) => format!("Press {crouch} as the enemy grabs you to break the throw."),
        (6, 0..=1) => format!(
            "Turn the camera with {}.",
            key("Camera left / right").unwrap_or_else(|| "the right stick".into())
        ),
        (6, 2) => format!(
            "Adjust camera height with {}.",
            key("Camera up / down").unwrap_or_else(|| "the right stick".into())
        ),
        (6, 3) => format!("Hold {look} to enter first person."),
        (6, 4..=5) => format!(
            "In first person, use {} to look around.",
            label("Left stick")
        ),
        (6, 6..=8) => "You can look around while crouching or hugging a wall.".into(),
        (7, 0..=1) => format!(
            "Swim with {}, jump with {jump} or hide with {crouch}.",
            label("Left stick")
        ),
        (7, 2) => "Running through shallow water alerts guards.".into(),
        (7, 3..=4) => "Walk or crouch to move quietly through shallow water.".into(),
        (8, 0) => format!("Press {} to open or close the map.", label("Select")),
        (8, 1..=2) => format!("Hold {crouch} and {guard} near a fallen guard to carry the body."),
        (8, 3) => format!("Release {crouch} or {guard} to put the body down."),
        _ => return None,
    })
}

// One-based numbers match the labels printed on the EXTRA.BIN pages.
// The lesson menus always use physical buttons. The descriptions refer
// to the assignments the player will use on entering the practice area.
fn instruction(
    lesson: usize,
    page: usize,
    pad: Controls,
    key: impl Fn(&str) -> Option<String>,
) -> Option<String> {
    let label = |name: &str| key(name).map_or_else(|| name.to_owned(), |k| format!("{k} ({name})"));
    let [attack, guard, item, jump, crouch, lock, look, cycle] = buttons(pad, label);
    let select = label("Select");
    let engage = if pad.toggle_lock { "Press" } else { "Hold" };
    Some(match (lesson, page) {
        (1, 1) => format!(
            "{} to move, {crouch} to crouch, {jump} to jump.",
            label("Left stick")
        ),
        (1, 2) | (7, 2) if let Some(walk) = key("Walk") => {
            if lesson == 1 {
                format!("Hold {walk} while moving to walk. Release it to run.")
            } else {
                format!("Hold {walk} while swimming to slow down. Release it to swim faster.")
            }
        }
        (1, 2) => "Tilt the left stick slightly to walk or farther to run.".into(),
        (1, 3) => "Walk through shallow water to avoid splashing and alerting guards.".into(),
        (1, 4) => {
            format!("Hold {crouch} and move to sneak. Add {jump} to roll, or stay still to flip.")
        }
        (1, 5) => "Crouch to move quietly and hide behind low cover.".into(),
        (1, 6) => format!("Press {jump} again in the air to double jump or kick off a wall."),
        (1, 7) => {
            format!("Press {crouch} on landing to recover faster. Use the hook for high ledges.")
        }
        (2, 1) => format!("{engage} {lock} to focus. Use {crouch} at a wall or {jump} at a ledge."),
        (2, 2) => "Jump to a ledge. Shimmy sideways, press up to climb or down to drop.".into(),
        (2, 3) => "Hang from a ledge to scout above it or move across a gap.".into(),
        (2, 4) => {
            format!("Hold {crouch} by a wall and move along it. Release or move away to detach.")
        }
        (2, 5) => "Hug the wall to peek around corners or open a door from the side.".into(),
        (2, 6) => format!("{engage} {lock} to face forward while moving sideways."),
        (2, 7) => "Use focus to walk quietly. Near an enemy it becomes a lock-on.".into(),
        (2, 8) => {
            format!("While focused, press {jump} to flip forward or add a direction to step.")
        }
        (2, 9) => "Crouch and move into a crawlspace. Only training marks the entrances.".into(),
        (2, 10) => {
            "Crawl through to the next area or hide inside. Only some tools work there.".into()
        }
        (3, 1) => {
            format!("Cycle tools with {cycle} or D-pad left and right. Use the item with {item}.")
        }
        (3, 2) => format!(
            "D-pad up selects the hook. Down selects a health potion if available. Press {item} to use."
        ),
        (3, 3) => format!(
            "Hold {item}, aim with the left stick and release. Cancel with {crouch} or {attack}."
        ),
        (3, 4) => format!(
            "Release {item} to cast the hook at a bright target. Press {item} again to let go."
        ),
        (3, 5) => "Chain hook throws to climb quickly or let go above an enemy.".into(),
        (4, 1) => format!("Approach an unaware enemy and press {attack} at close range."),
        (4, 2) => format!(
            "Press {attack} when the gauge lights up. Catch two enemies in range for a double kill."
        ),
        (4, 3) => {
            "A lethal hit on an unaware enemy can count as a stealth kill, even with a tool.".into()
        }
        (4, 4) => format!(
            "Press {attack} when the gauge flashes for better rewards. Double kills offer two chances."
        ),
        (4, 5) => format!(
            "Perfect range awards the bonus automatically. Press {guard} to skip the scene."
        ),
        (4, 6) => {
            "The Ki meter shows whether guards are unaware, suspicious, searching or alert.".into()
        }
        (4, 7) => "A rising green Ki reading means an unaware guard is getting closer.".into(),
        (4, 8) => "Approach from outside the guard’s forward field of view.".into(),
        (4, 9) => "A searching guard can spot you immediately. Hide until the search ends.".into(),
        (4, 10) => {
            "Above 10 Ki you may be visible. Stay low and check corners before crossing.".into()
        }
        (4, 11) => {
            "When suspicion rises, break sight by crouching, taking cover or climbing.".into()
        }
        (4, 12) => "If spotted, fight or run. Defeating an alert guard earns fewer rewards.".into(),
        (4, 13) => {
            "Lose your pursuer, wait for the alert to end and try another stealth kill.".into()
        }
        (4, 14) => "Plan an escape route before a guard starts chasing you.".into(),
        (4, 15) => {
            "Double back through familiar ground, grapple up high or escape into water.".into()
        }
        (5, 1) => {
            format!("Attack with {attack}, guard with {guard} and break throws with {crouch}.")
        }
        (5, 2) => format!(
            "Tap {attack} for a combo. Add back to branch it. Press forward and {guard} to throw."
        ),
        (5, 3) => format!("Press {attack} during a step, jump or crouch, or near a fallen enemy."),
        (5, 4) => "Step out of a combo after Rin’s second strike or Ayame’s third.".into(),
        (5, 5) => format!("Guarding cannot stop a throw. Press {crouch} as the enemy grabs you."),
        (5, 6) => {
            "Throw escape timing depends on the move. Anticipate a grab at close range.".into()
        }
        (5, 7) => {
            format!("{engage} {lock} near a foe to face them. Step sideways to circle behind them.")
        }
        (5, 8) => {
            "Face the enemy you want before locking on. Nearer targets in front take priority."
                .into()
        }
        (6, 1) => format!("Use {look} for first person or the right stick to turn the camera."),
        (6, 2) => format!("Hold {look} and use the left stick to look around in first person."),
        (6, 3) => match key("Right stick") {
            Some(keys) => format!("Turn the camera with {keys} (up, left, down, right)."),
            None => "Move the right stick to turn the camera around your ninja.".into(),
        },
        (6, 4) => {
            "Turn the camera while crouching or focused to look around without moving.".into()
        }
        (7, 1) => format!("Swim with the left stick. Hide with {crouch} or jump with {jump}."),
        (7, 2) => "Tilt the left stick gently to swim slowly or fully to swim faster.".into(),
        (7, 3) => "Roll into the water for a quiet entry. Swimming fast is still quiet.".into(),
        (7, 4) => format!("Hold {crouch} to hide underwater. Release it to move again."),
        (7, 5) => {
            "Hiding underwater reduces your visibility, but searching guards may still spot you."
                .into()
        }
        (7, 6) => format!("Press {jump} to leap out of the water, even while hiding."),
        (7, 7) => {
            "A jump from water has no second jump. Landing back in the water makes noise.".into()
        }
        (7, 8) => "You can use the hook while swimming. Most other tools are unavailable.".into(),
        (8, 1) => {
            format!(
                "Use {select} for the map. Hold {guard} while crouched by a body to pick it up."
            )
        }
        (8, 2) => {
            format!(
                "Press {select} to open or close the map. Boss fights and other lessons disable it."
            )
        }
        (8, 3) => {
            format!("Carry with the left stick. Release {crouch} or {guard} to put the body down.")
        }
        (8, 4) => {
            "Hide bodies before guards see them. Carrying a body limits movement and tool use."
                .into()
        }
        _ => return None,
    })
}
