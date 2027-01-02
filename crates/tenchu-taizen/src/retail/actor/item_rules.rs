use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn itemAllowed(&self, character: i32, id: i32) -> i32 {
        let mut choice1 = character;
        'cases1: loop {
            match choice1 {
                2 => {
                    match id {
                        0x2748 | 0x2749 | 0x2746 | 0x274d | 0x2745 | 0x2744 => {
                            return 0;
                        }
                        _ => {}
                    }
                    return 1;
                }
                3 => {
                    match id {
                        0x2742 | 0x2730 | 0x2739 | 0x274d | 0x2745 | 0x2744 => {
                            return 0;
                        }
                        _ => {}
                    }
                    return 1;
                }
                4 => {
                    match id {
                        0x2742 | 0x2730 | 0x2739 | 0x2748 | 0x2749 | 0x2746 => {
                            return 0;
                        }
                        _ => {}
                    }
                    return 1;
                }
                5 => {
                    match id {
                        0x2711 | 0x2724 | 0x274f | 0x2734 => {
                            return 1;
                        }
                        _ => {
                            return 0;
                        }
                    }
                    choice1 = 999;
                    continue 'cases1;
                }
                _ => {
                    return 1;
                }
            }
            break;
        }
        0
    }
}
