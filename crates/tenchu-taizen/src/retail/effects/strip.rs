use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn makeEffectStrip(
        &self,
        left: i32,
        right: i32,
        mut curve: i32,
        facing: i32,
        count: i32,
        width: f32,
    ) {
        let locals = self.locals(64);
        let direction = locals.at(0);
        let offset = locals.at(16);
        let previous = locals.at(32);
        let normal = locals.at(48);
        let mut i: i32 = 0;
        let mut result: i32 = 0;
        let mut first: i32 = 0;
        let mut second: i32 = 0;
        let mut result2: i32 = 0;
        let mut source: i32 = 0;
        let mut result3: i32 = 0;
        let mut source2: i32 = 0;
        let mut result4: i32 = 0;
        let mut source3: i32 = 0;
        let mut result5: i32 = 0;
        let mut first2: i32 = 0;
        let mut second2: i32 = 0;
        let mut result6: i32 = 0;
        let mut first3: i32 = 0;
        let mut second3: i32 = 0;
        let mut result7: i32 = 0;
        let mut source4: i32 = 0;
        let mut result8: i32 = 0;
        let mut first4: i32 = 0;
        let mut second4: i32 = 0;
        let mut result9: i32 = 0;
        let mut source5: i32 = 0;
        let mut result10: i32 = 0;
        let mut source6: i32 = 0;
        let mut result11: i32 = 0;
        let mut first5: i32 = 0;
        let mut second5: i32 = 0;
        let mut result12: i32 = 0;
        let mut source7: i32 = 0;
        let mut result13: i32 = 0;
        let mut source8: i32 = 0;
        let mut result14: i32 = 0;
        let mut first6: i32 = 0;
        let mut second6: i32 = 0;
        let mut result15: i32 = 0;
        let mut first7: i32 = 0;
        let mut second7: i32 = 0;
        let mut result16: i32 = 0;
        let mut source9: i32 = 0;
        let mut result17: i32 = 0;
        let mut first8: i32 = 0;
        let mut second8: i32 = 0;
        let mut result18: i32 = 0;
        let mut first9: i32 = 0;
        let mut second9: i32 = 0;
        'cycle1: loop {
            result = direction;
            first = curve + 16;
            second = curve;
            self.subtractXYZ(result, first, second);
            if !(0 != 0) {
                break 'cycle1;
            }
        }
        'cycle2: loop {
            result2 = direction;
            source = direction;
            self.normalizeXYZ(result2, source);
            if !(0 != 0) {
                break 'cycle2;
            }
        }
        self.crossProduct(normal, direction, facing);
        'cycle3: loop {
            result3 = normal;
            source2 = normal;
            self.normalizeXYZ(result3, source2);
            if !(0 != 0) {
                break 'cycle3;
            }
        }
        'cycle4: loop {
            result4 = offset;
            source3 = normal;
            self.scaleXYZ(result4, width, source3);
            if !(0 != 0) {
                break 'cycle4;
            }
        }
        'cycle5: loop {
            result5 = left;
            first2 = curve;
            second2 = offset;
            self.addXYZ(result5, first2, second2);
            if !(0 != 0) {
                break 'cycle5;
            }
        }
        'cycle6: loop {
            result6 = right;
            first3 = curve;
            second3 = offset;
            self.subtractXYZ(result6, first3, second3);
            if !(0 != 0) {
                break 'cycle6;
            }
        }
        {
            let prior_value = curve;
            curve = prior_value.wrapping_add(16);
        };
        self.put_f32(left + field::Vec4_w, 1.0f32);
        self.put_f32(right + field::Vec4_w, 1.0f32);
        i = 1;
        'cycle7: while i < (count - 1) {
            'cycle8: loop {
                result7 = previous;
                source4 = normal;
                self.storeVector(result7, source4);
                if !(0 != 0) {
                    break 'cycle8;
                }
            }
            'cycle9: loop {
                result8 = direction;
                first4 = curve + 16;
                second4 = curve;
                self.subtractXYZ(result8, first4, second4);
                if !(0 != 0) {
                    break 'cycle9;
                }
            }
            'cycle10: loop {
                result9 = direction;
                source5 = direction;
                self.normalizeXYZ(result9, source5);
                if !(0 != 0) {
                    break 'cycle10;
                }
            }
            self.crossProduct(normal, direction, facing);
            'cycle11: loop {
                result10 = normal;
                source6 = normal;
                self.normalizeXYZ(result10, source6);
                if !(0 != 0) {
                    break 'cycle11;
                }
            }
            'cycle12: loop {
                result11 = offset;
                first5 = previous;
                second5 = normal;
                self.addXYZ(result11, first5, second5);
                if !(0 != 0) {
                    break 'cycle12;
                }
            }
            'cycle13: loop {
                result12 = offset;
                source7 = offset;
                self.normalizeXYZ(result12, source7);
                if !(0 != 0) {
                    break 'cycle13;
                }
            }
            'cycle14: loop {
                result13 = offset;
                source8 = offset;
                self.scaleXYZ(result13, width, source8);
                if !(0 != 0) {
                    break 'cycle14;
                }
            }
            'cycle15: loop {
                result14 = left + i * 16;
                first6 = curve;
                second6 = offset;
                self.addXYZ(result14, first6, second6);
                if !(0 != 0) {
                    break 'cycle15;
                }
            }
            'cycle16: loop {
                result15 = right + i * 16;
                first7 = curve;
                second7 = offset;
                self.subtractXYZ(result15, first7, second7);
                if !(0 != 0) {
                    break 'cycle16;
                }
            }
            {
                let prior_value = curve;
                curve = prior_value.wrapping_add(16);
            };
            self.put_f32((left + i * 16) + field::Vec4_w, 1.0f32);
            self.put_f32((right + i * 16) + field::Vec4_w, 1.0f32);
            i = i.wrapping_add(1);
        }
        'cycle17: loop {
            result16 = offset;
            source9 = normal;
            self.scaleXYZ(result16, width, source9);
            if !(0 != 0) {
                break 'cycle17;
            }
        }
        'cycle18: loop {
            result17 = left + i * 16;
            first8 = curve;
            second8 = offset;
            self.addXYZ(result17, first8, second8);
            if !(0 != 0) {
                break 'cycle18;
            }
        }
        'cycle19: loop {
            result18 = right + i * 16;
            first9 = curve;
            second9 = offset;
            self.subtractXYZ(result18, first9, second9);
            if !(0 != 0) {
                break 'cycle19;
            }
        }
        self.put_f32((left + i * 16) + field::Vec4_w, 1.0f32);
        self.put_f32((right + i * 16) + field::Vec4_w, 1.0f32);
    }
}
