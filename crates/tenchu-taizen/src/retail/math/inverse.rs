use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn storeColumn(&self, dst: i32, src: i32) {
        let out: i32 = dst;
        self.storeVector(out, src);
    }
    pub(crate) fn invertMatrix(&self, src: i32, dst: i32) {
        let locals = self.locals(128);
        let rows = locals.at(0);
        let mut column: i32 = 0;
        self.storeColumn(
            ((rows + 0) + field::AugmentedRow_halves) + 0,
            (src + field::Matrix_column) + 0,
        );
        self.storeColumn(
            ((rows + 32) + field::AugmentedRow_halves) + 0,
            (src + field::Matrix_column) + 16,
        );
        self.storeColumn(
            ((rows + 64) + field::AugmentedRow_halves) + 0,
            (src + field::Matrix_column) + 32,
        );
        self.storeColumn(
            ((rows + 96) + field::AugmentedRow_halves) + 0,
            (src + field::Matrix_column) + 48,
        );
        column = ((rows + 0) + field::AugmentedRow_halves) + 16;
        self.write4(column, glam::Vec4::X);
        column = ((rows + 32) + field::AugmentedRow_halves) + 16;
        self.write4(column, glam::Vec4::Y);
        column = ((rows + 64) + field::AugmentedRow_halves) + 16;
        self.write4(column, glam::Vec4::Z);
        self.defaultVector(((rows + 96) + field::AugmentedRow_halves) + 16);
        self.reduceMatrix(rows);
        self.storeColumn(
            (dst + field::Matrix_column) + 0,
            ((rows + 0) + field::AugmentedRow_halves) + 16,
        );
        self.storeColumn(
            (dst + field::Matrix_column) + 16,
            ((rows + 32) + field::AugmentedRow_halves) + 16,
        );
        self.storeColumn(
            (dst + field::Matrix_column) + 32,
            ((rows + 64) + field::AugmentedRow_halves) + 16,
        );
        self.storeColumn(
            (dst + field::Matrix_column) + 48,
            ((rows + 96) + field::AugmentedRow_halves) + 16,
        );
    }
    pub(crate) fn eliminateColumn(
        &self,
        pivots: i32,
        mut row: u32,
        mut column: u32,
        matrix: i32,
    ) -> f32 {
        let mut i: u32 = 0;
        let mut value: f32 = 0.0f32;
        let mut divisor: f32 = 0.0f32;
        let mut determinant: f32 = 1.0f32;
        let mut largest: f32 = (self
            .f32(((matrix + (row as i32) * 32) + field::AugmentedRow_values) + (column as i32) * 4)
            as f64)
            .abs() as f32;
        let mut pivot: u32 = row;
        let mut searching: i32 = 1;
        'cycle1: while searching != 0 {
            searching = 0;
            i = (row as u32).wrapping_add(1);
            'cycle2: while i < 4 {
                value = (self.f32(
                    ((matrix + (i as i32) * 32) + field::AugmentedRow_values) + (column as i32) * 4,
                ) as f64)
                    .abs() as f32;
                if value > largest {
                    largest = value;
                    pivot = i;
                }
                i = i.wrapping_add(1);
            }
            if (0.0f32 == largest) && (column <= 1) {
                column = column.wrapping_add(1);
                searching = 1;
                largest = (self.f32(
                    ((matrix + (row as i32) * 32) + field::AugmentedRow_values)
                        + (column as i32) * 4,
                ) as f64)
                    .abs() as f32;
                pivot = row;
            }
        }
        if !(largest > 0.0f32) {
            'cycle3: while row < 4 {
                self.put_i32(pivots + (row as i32) * 4, -1);
                row = row.wrapping_add(1);
            }
            return 0.0f32;
        }
        self.put_i32(pivots + (row as i32) * 4, column as i32);
        if pivot != row {
            self.swapRows(row, pivot, matrix);
            determinant = -determinant;
        }
        divisor = self
            .f32(((matrix + (row as i32) * 32) + field::AugmentedRow_values) + (column as i32) * 4);
        determinant = determinant * divisor;
        divisor = 1.0f32 / divisor;
        self.scaleRow(row, divisor, matrix);
        self.put_f32(
            ((matrix + (row as i32) * 32) + field::AugmentedRow_values) + (column as i32) * 4,
            1.0f32,
        );
        i = (row as u32).wrapping_add(1);
        'cycle4: while i < 4 {
            self.addScaledRow(
                row,
                i,
                -self.f32(
                    ((matrix + (i as i32) * 32) + field::AugmentedRow_values) + (column as i32) * 4,
                ),
                matrix,
            );
            self.put_f32(
                ((matrix + (i as i32) * 32) + field::AugmentedRow_values) + (column as i32) * 4,
                0.0f32,
            );
            i = i.wrapping_add(1);
        }
        if (row <= 2) && (row <= 2) {
            determinant = determinant
                * self.eliminateColumn(
                    pivots,
                    (row as u32).wrapping_add(1),
                    (column as u32).wrapping_add(1),
                    matrix,
                );
        }
        determinant
    }
    pub(crate) fn swapRows(&self, first: u32, second: u32, matrix: i32) {
        let mut tmp: f32 = 0.0f32;
        let mut i: u32 = 0;
        'cycle1: while i < 8 {
            tmp = self.f32(
                ((matrix + (first as i32) * 32) + field::AugmentedRow_values) + (i as i32) * 4,
            );
            self.put_f32(
                ((matrix + (first as i32) * 32) + field::AugmentedRow_values) + (i as i32) * 4,
                self.f32(
                    ((matrix + (second as i32) * 32) + field::AugmentedRow_values) + (i as i32) * 4,
                ),
            );
            self.put_f32(
                ((matrix + (second as i32) * 32) + field::AugmentedRow_values) + (i as i32) * 4,
                tmp,
            );
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn scaleRow(&self, row: u32, factor: f32, matrix: i32) {
        let mut i: u32 = 0;
        'cycle1: while i < 8 {
            {
                let place =
                    ((matrix + (row as i32) * 32) + field::AugmentedRow_values) + (i as i32) * 4;
                self.put_f32(place, self.f32(place) * factor);
            };
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn addScaledRow(&self, from: u32, to: u32, factor: f32, matrix: i32) {
        let mut i: u32 = 0;
        'cycle1: while i < 8 {
            {
                let place =
                    ((matrix + (to as i32) * 32) + field::AugmentedRow_values) + (i as i32) * 4;
                self.put_f32(
                    place,
                    self.f32(place)
                        + (factor
                            * self.f32(
                                ((matrix + (from as i32) * 32) + field::AugmentedRow_values)
                                    + (i as i32) * 4,
                            )),
                );
            };
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn reduceMatrix(&self, matrix: i32) {
        let locals = self.locals(16);
        let pivots = locals.at(0);
        let mut row: u32 = 0;
        let mut column: i32 = 0;
        let mut i: u32 = 0;
        self.eliminateColumn(pivots, 0, 0, matrix);
        row = 3;
        'cycle1: while row > 0 {
            column = self.i32(pivots + (row as i32) * 4);
            if column == -1 {
                row = row.wrapping_sub(1);
                continue 'cycle1;
            }
            i = 0;
            'cycle2: while i < row {
                self.addScaledRow(
                    row,
                    i,
                    -self.f32(
                        ((matrix + (i as i32) * 32) + field::AugmentedRow_values) + column * 4,
                    ),
                    matrix,
                );
                self.put_f32(
                    ((matrix + (i as i32) * 32) + field::AugmentedRow_values) + column * 4,
                    0.0f32,
                );
                i = i.wrapping_add(1);
            }
            row = row.wrapping_sub(1);
        }
    }
}
