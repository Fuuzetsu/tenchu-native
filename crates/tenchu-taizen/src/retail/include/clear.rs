use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn clearBytes(&self, memory: i32, size: i32) {
        let mut p: i32 = memory;
        let mut n: i32 = size;
        if p != 0 {
            'cycle1: loop {
                self.put_u8(
                    {
                        let prior_value = p;
                        p = prior_value.wrapping_add(1);
                        prior_value
                    },
                    0,
                );
                if !({
                    let prior_value = n;
                    n = prior_value.wrapping_sub(1);
                    n
                } != 0)
                {
                    break 'cycle1;
                }
            }
        }
    }
}
