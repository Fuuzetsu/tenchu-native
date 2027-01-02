use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn swapMatches(&self, left: i32, right: i32) {
        let key: f32 = self.f32(left + field::ReadingMatch_key);
        let candidate: i32 = self.i32(left + field::ReadingMatch_candidate);
        self.put_f32(
            left + field::ReadingMatch_key,
            self.f32(right + field::ReadingMatch_key),
        );
        self.put_i32(
            left + field::ReadingMatch_candidate,
            self.i32(right + field::ReadingMatch_candidate),
        );
        self.put_f32(right + field::ReadingMatch_key, key);
        self.put_i32(right + field::ReadingMatch_candidate, candidate);
    }
    pub(crate) fn sortReadings(&self, matches: i32, first: i32, last: i32) {
        let locals = self.locals(16);
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut pivot: f32 = 0.0f32;
        let entry = locals.at(0);
        i = first;
        j = last;
        pivot = 0.5f32
            * (self.f32((matches + i * 8) + field::ReadingMatch_key)
                + self.f32((matches + j * 8) + field::ReadingMatch_key));
        if (last - first) <= 49 {
            i = last - 1;
            'cycle1: while i >= first {
                self.memset(entry, 0, 8);
                self.put_f32(entry + 0, 0.0f32);
                self.put_f32(
                    entry + field::ReadingMatch_key,
                    self.f32((matches + i * 8) + field::ReadingMatch_key),
                );
                self.put_i32(
                    entry + field::ReadingMatch_candidate,
                    self.i32((matches + i * 8) + field::ReadingMatch_candidate),
                );
                j = i + 1;
                'cycle2: while j <= last {
                    if self.f32((matches + j * 8) + field::ReadingMatch_key)
                        >= self.f32(entry + field::ReadingMatch_key)
                    {
                        break 'cycle2;
                    }
                    self.put_f32(
                        (matches + (j - 1) * 8) + field::ReadingMatch_key,
                        self.f32((matches + j * 8) + field::ReadingMatch_key),
                    );
                    self.put_i32(
                        (matches + (j - 1) * 8) + field::ReadingMatch_candidate,
                        self.i32((matches + j * 8) + field::ReadingMatch_candidate),
                    );
                    j = j.wrapping_add(1);
                }
                self.put_f32(
                    (matches + (j - 1) * 8) + field::ReadingMatch_key,
                    self.f32(entry + field::ReadingMatch_key),
                );
                self.put_i32(
                    (matches + (j - 1) * 8) + field::ReadingMatch_candidate,
                    self.i32(entry + field::ReadingMatch_candidate),
                );
                i = i.wrapping_sub(1);
            }
            return;
        }
        'cycle3: loop {
            'cycle4: while self.f32((matches + i * 8) + field::ReadingMatch_key) < pivot {
                i = i.wrapping_add(1);
            }
            'cycle5: while self.f32((matches + j * 8) + field::ReadingMatch_key) > pivot {
                j = j.wrapping_sub(1);
            }
            if i >= j {
                break 'cycle3;
            }
            self.swapMatches(
                matches + {
                    let prior_value = i;
                    i = prior_value.wrapping_add(1);
                    prior_value
                } * 8,
                matches + {
                    let prior_value = j;
                    j = prior_value.wrapping_sub(1);
                    prior_value
                } * 8,
            );
        }
        if first < (i - 1) {
            self.sortReadings(matches, first, i - 1);
        }
        if last > (j + 1) {
            self.sortReadings(matches, j + 1, last);
        }
    }
    pub(crate) fn findKanji(&self, text: i32, count: i32) {
        let locals = self.locals(6160);
        let found = locals.at(0);
        let order = locals.at(2048);
        let mut i: i32 = 0;
        let mut n: i32 = 0;
        let mut on: i32 = 0;
        let mut kun: i32 = 0;
        let mut strokes: i32 = 0;
        let mut out: i32 = 0;
        let mut previous: i32 = 0;
        let key = locals.at(6144);
        let mut kana: u32 = 0;
        let mut kana2: u32 = 0;
        let mut group: i32 = 0;
        n = 0;
        on = data::onReadings;
        kun = data::kunReadings;
        strokes = data::strokeCounts;
        self.put_u64(key + field::Reading_packed, 0);
        if count == 0 {
            self.put_i32(data::candidateCount, 0);
            return;
        }
        let mut choice1 = count;
        'cases1: loop {
            match choice1 {
                3 => {
                    kana = self.u32(
                        (((data::onReadings + (self.u16(text + 4) as i32) * 16)
                            + field::GlyphReadings_first)
                            + field::Reading_halves)
                            + 0,
                    );
                    {
                        let place = (key + field::Reading_halves) + 4;
                        self.put_u32(place, self.u32(place) | kana);
                    };
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    {
                        let place = (key + field::Reading_halves) + 0;
                        self.put_u32(
                            place,
                            self.u32(place)
                                | self
                                    .u32(
                                        (((data::onReadings + (self.u16(text + 2) as i32) * 16)
                                            + field::GlyphReadings_first)
                                            + field::Reading_halves)
                                            + 0,
                                    )
                                    .wrapping_shl(16),
                        );
                    };
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    kana2 = self.u32(
                        (((data::onReadings + (self.u16(text + 0) as i32) * 16)
                            + field::GlyphReadings_first)
                            + field::Reading_halves)
                            + 0,
                    );
                    {
                        let place = (key + field::Reading_halves) + 0;
                        self.put_u32(place, self.u32(place) | kana2);
                    };
                    break 'cases1;
                }
                _ => {
                    {
                        let place = (key + field::Reading_halves) + 4;
                        self.put_u32(
                            place,
                            self.u32(place)
                                | self
                                    .u32(
                                        (((data::onReadings + (self.u16(text + 6) as i32) * 16)
                                            + field::GlyphReadings_first)
                                            + field::Reading_halves)
                                            + 0,
                                    )
                                    .wrapping_shl(16),
                        );
                    };
                    choice1 = 3;
                    continue 'cases1;
                }
            }
            break;
        }
        if !(self.u64(key + field::Reading_packed) != 0) {
            self.put_i32(data::candidateCount, 0);
            return;
        }
        on = on + 10080;
        kun = kun + 10080;
        i = 630;
        'cycle2: while i < 7315 {
            if self.u64((on + field::GlyphReadings_first) + field::Reading_packed)
                == self.u64(key + field::Reading_packed)
            {
                'cycle3: loop {
                    self.put_u16((found + n * 4) + field::Candidate_glyph, i as u16);
                    self.put_i8(
                        (found + n * 4) + field::Candidate_strokes,
                        self.i8(strokes + i),
                    );
                    self.put_i8((found + n * 4) + field::Candidate_kun, 0);
                    self.put_i32(
                        (order + n * 8) + field::ReadingMatch_candidate,
                        found + n * 4,
                    );
                    self.put_f32(
                        (order + n * 8) + field::ReadingMatch_key,
                        (((self.i8(strokes + i) as i32) * 2) + (!(0 != 0) as i32)) as f32,
                    );
                    n = n.wrapping_add(1);
                    if !(0 != 0) {
                        break 'cycle3;
                    }
                }
            } else if self.u64((on + field::GlyphReadings_second) + field::Reading_packed)
                == self.u64(key + field::Reading_packed)
            {
                'cycle4: loop {
                    self.put_u16((found + n * 4) + field::Candidate_glyph, i as u16);
                    self.put_i8(
                        (found + n * 4) + field::Candidate_strokes,
                        self.i8(strokes + i),
                    );
                    self.put_i8((found + n * 4) + field::Candidate_kun, 0);
                    self.put_i32(
                        (order + n * 8) + field::ReadingMatch_candidate,
                        found + n * 4,
                    );
                    self.put_f32(
                        (order + n * 8) + field::ReadingMatch_key,
                        (((self.i8(strokes + i) as i32) * 2) + (!(0 != 0) as i32)) as f32,
                    );
                    n = n.wrapping_add(1);
                    if !(0 != 0) {
                        break 'cycle4;
                    }
                }
            } else if self.u64((kun + field::GlyphReadings_first) + field::Reading_packed)
                == self.u64(key + field::Reading_packed)
            {
                'cycle5: loop {
                    self.put_u16((found + n * 4) + field::Candidate_glyph, i as u16);
                    self.put_i8(
                        (found + n * 4) + field::Candidate_strokes,
                        self.i8(strokes + i),
                    );
                    self.put_i8((found + n * 4) + field::Candidate_kun, 1);
                    self.put_i32(
                        (order + n * 8) + field::ReadingMatch_candidate,
                        found + n * 4,
                    );
                    self.put_f32(
                        (order + n * 8) + field::ReadingMatch_key,
                        (((self.i8(strokes + i) as i32) * 2) + (!(1 != 0) as i32)) as f32,
                    );
                    n = n.wrapping_add(1);
                    if !(0 != 0) {
                        break 'cycle5;
                    }
                }
            } else if self.u64((kun + field::GlyphReadings_second) + field::Reading_packed)
                == self.u64(key + field::Reading_packed)
            {
                'cycle6: loop {
                    self.put_u16((found + n * 4) + field::Candidate_glyph, i as u16);
                    self.put_i8(
                        (found + n * 4) + field::Candidate_strokes,
                        self.i8(strokes + i),
                    );
                    self.put_i8((found + n * 4) + field::Candidate_kun, 1);
                    self.put_i32(
                        (order + n * 8) + field::ReadingMatch_candidate,
                        found + n * 4,
                    );
                    self.put_f32(
                        (order + n * 8) + field::ReadingMatch_key,
                        (((self.i8(strokes + i) as i32) * 2) + (!(1 != 0) as i32)) as f32,
                    );
                    n = n.wrapping_add(1);
                    if !(0 != 0) {
                        break 'cycle6;
                    }
                }
            }
            {
                let prior_value = on;
                on = prior_value.wrapping_add(16);
            };
            {
                let prior_value = kun;
                kun = prior_value.wrapping_add(16);
            };
            i = i.wrapping_add(1);
        }
        if n > 1 {
            self.sortReadings(order, 0, n - 1);
        }
        out = 0;
        previous = -1;
        i = 0;
        'cycle7: while i < n {
            group = self.i8(self.i32((order + i * 8) + field::ReadingMatch_candidate)
                + field::Candidate_strokes) as i32;
            if group != previous {
                self.put_u16((data::candidates + out * 4) + field::Candidate_glyph, 0);
                self.put_i8(
                    (data::candidates + out * 4) + field::Candidate_strokes,
                    group as i8,
                );
                self.put_i8((data::candidates + out * 4) + field::Candidate_kun, 0);
                out = out.wrapping_add(1);
                previous = group;
            }
            self.put_u16(
                (data::candidates + out * 4) + field::Candidate_glyph,
                self.u16(
                    self.i32((order + i * 8) + field::ReadingMatch_candidate)
                        + field::Candidate_glyph,
                ),
            );
            self.put_i8((data::candidates + out * 4) + field::Candidate_strokes, 0);
            self.put_i8(
                (data::candidates + out * 4) + field::Candidate_kun,
                self.i8(self.i32((order + i * 8) + field::ReadingMatch_candidate)
                    + field::Candidate_kun),
            );
            out = out.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        self.put_i32(data::candidateCount, out);
    }
}
