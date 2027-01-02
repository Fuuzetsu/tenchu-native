use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn playerHit(&self, attacker: i32, target: i32) {
        self.put_i32(attacker + field::Hitbox_lastContact, target);
        self.put_i8(attacker + field::Hitbox_hitKind, 0);
        self.put_i32(target + field::Hitbox_contactActor, attacker);
        self.put_i8(target + field::Hitbox_contactKind, 1);
    }
    pub(crate) fn bodyContact(&self, a: i32, b: i32) {
        self.put_i32(a + field::Hitbox_contactActor, b);
        self.put_i8(a + field::Hitbox_contactKind, 0);
        self.put_i32(b + field::Hitbox_contactActor, a);
        self.put_i8(b + field::Hitbox_contactKind, 0);
    }
    pub(crate) fn checkCluster(&self, launcher: i32, target: i32) {
        let mut shot: i32 = 0;
        let body: i32 = target + field::Hitbox_body;
        let mut i: i32 = 0;
        'cycle1: while i < 4 {
            if {
                shot = self.i32(
                    ((launcher + field::HeldObject_cluster) + field::HeldObject_shots) + i * 4,
                );
                shot
            } != 0
            {
                if self.hitVolumesOverlap(
                    ((shot + field::HeldObject_hit) + field::Hitbox_volumes) + 0,
                    body,
                ) != 0
                {
                    self.put_i32(target + field::Hitbox_contactActor, shot);
                    self.put_i8(target + field::Hitbox_contactKind, 1);
                    if !(((self.u16((shot + field::HeldObject_hit) + field::Hitbox_group) as i32)
                        & 1)
                        != 0)
                    {
                        self.put_i32(
                            (shot + field::HeldObject_hit) + field::Hitbox_lastContact,
                            target,
                        );
                        self.put_i8((shot + field::HeldObject_hit) + field::Hitbox_hitKind, 0);
                    }
                    break 'cycle1;
                }
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn applyAttack(&self, attacker: i32, target: i32) {
        self.put_i32(target + field::Hitbox_contactActor, attacker);
        if ((self.u16(attacker + field::Hitbox_group) as i32) & 4) != 0 {
            self.put_i8(target + field::Hitbox_contactKind, 1);
        } else {
            self.put_i8(target + field::Hitbox_contactKind, 2);
        }
    }
    pub(crate) fn detectHits(&self) {
        let mut count: i32 = 0;
        let mut boxIndex: i32 = 0;
        let mut body: i32 = 0;
        let mut player: i32 = 0;
        let mut hits: i32 = 0;
        let mut otherBody: i32 = 0;
        let mut other: i32 = 0;
        let mut box_: i32 = 0;
        let mut i: i32 = 0;
        let mut nearZ: f32 = 0.0f32;
        let mut farZ: f32 = 0.0f32;
        let mut opponent: i32 = 0;
        let mut matched: i32 = 0;
        let mut first: i32 = 0;
        let mut matched2: i32 = 0;
        let mut slot: i32 = 0;
        'cycle1: while slot < 2 {
            player = self.i32(data::collisionPlayers + slot * 4);
            if !(player != 0) {
                slot = slot.wrapping_add(1);
                continue 'cycle1;
            }
            opponent = 0;
            'cycle2: while opponent < 2 {
                other = self.i32(data::collisionPlayers + opponent * 4);
                if !(other != 0) || (player == other) {
                    opponent = opponent.wrapping_add(1);
                    continue 'cycle2;
                }
                if ((self.u8(player + field::Hitbox_faction) as i32)
                    == (self.u8(other + field::Hitbox_faction) as i32))
                    && (self.u8(player + field::Hitbox_faction) != 0)
                {
                    opponent = opponent.wrapping_add(1);
                    continue 'cycle2;
                }
                otherBody = other + field::Hitbox_body;
                if ((!(self.i32(player + field::Hitbox_lastContact) != 0)
                    && (self.i32((other + 80) + field::Hitbox_mode) != 0))
                    && ((self.i32(
                        (((player + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_type,
                    ) != 0)
                        || (self.i32(
                            (((player + field::Hitbox_volumes) + 48) + 16) + field::HitVolume_type,
                        ) != 0)))
                    && !(((self.u16(other + field::Hitbox_group) as i32) & 2) != 0)
                {
                    matched = 0;
                    'cycle3: loop {
                        if self.i32(
                            (((player + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_type,
                        ) != 0
                        {
                            matched = matched
                                + self.hitVolumesOverlap(
                                    (player + field::Hitbox_volumes) + 0,
                                    otherBody,
                                );
                        }
                        if !(matched != 0)
                            && (self.i32(
                                (((player + field::Hitbox_volumes) + 48) + 16)
                                    + field::HitVolume_type,
                            ) != 0)
                        {
                            matched = matched
                                + self.hitVolumesOverlap(
                                    (player + field::Hitbox_volumes) + 48,
                                    otherBody,
                                );
                        }
                        if !(0 != 0) {
                            break 'cycle3;
                        }
                    }
                    if matched != 0 {
                        self.playerHit(player, other);
                    }
                }
                opponent = opponent.wrapping_add(1);
            }
            slot = slot.wrapping_add(1);
        }
        slot = 0;
        'cycle4: while slot < 2 {
            player = self.i32(data::collisionPlayers + slot * 4);
            if !(player != 0) {
                slot = slot.wrapping_add(1);
                continue 'cycle4;
            }
            nearZ = self.f32(((player + 80) + field::Hitbox_position) + field::Vec4_z)
                - self.f32(data::playerHitRange);
            farZ = self.f32(((player + 80) + field::Hitbox_position) + field::Vec4_z)
                + self.f32(data::playerHitRange);
            body = player + field::Hitbox_body;
            first = 0;
            count = self.i16(data::hitboxCount) as i32;
            i = first;
            'cycle5: while i < count {
                other = self.i32(self.i32(data::hitboxes) + i * 4);
                otherBody = other + field::Hitbox_body;
                if nearZ > self.f32(((other + 80) + field::Hitbox_position) + field::Vec4_z) {
                    i = i.wrapping_add(1);
                    continue 'cycle5;
                }
                if farZ < self.f32(((other + 80) + field::Hitbox_position) + field::Vec4_z) {
                    break 'cycle5;
                }
                if ((!(self.i32(player + field::Hitbox_lastContact) != 0)
                    && (self.i32((other + 80) + field::Hitbox_mode) != 0))
                    && ((self.i32(
                        (((player + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_type,
                    ) != 0)
                        || (self.i32(
                            (((player + field::Hitbox_volumes) + 48) + 16) + field::HitVolume_type,
                        ) != 0)))
                    && !(((self.u16(other + field::Hitbox_group) as i32) & 2) != 0)
                {
                    matched2 = 0;
                    if ((self.u8(player + field::Hitbox_faction) as i32)
                        != (self.u8(other + field::Hitbox_faction) as i32))
                        || !(self.u8(player + field::Hitbox_faction) != 0)
                    {
                        'cycle6: loop {
                            if self.i32(
                                (((player + field::Hitbox_volumes) + 0) + 16)
                                    + field::HitVolume_type,
                            ) != 0
                            {
                                matched2 = matched2
                                    + self.hitVolumesOverlap(
                                        (player + field::Hitbox_volumes) + 0,
                                        otherBody,
                                    );
                            }
                            if !(matched2 != 0)
                                && (self.i32(
                                    (((player + field::Hitbox_volumes) + 48) + 16)
                                        + field::HitVolume_type,
                                ) != 0)
                            {
                                matched2 = matched2
                                    + self.hitVolumesOverlap(
                                        (player + field::Hitbox_volumes) + 48,
                                        otherBody,
                                    );
                            }
                            if !(0 != 0) {
                                break 'cycle6;
                            }
                        }
                        if matched2 != 0 {
                            self.playerHit(player, other);
                        }
                    }
                }
                if ((!(self.i32(player + field::Hitbox_contactActor) != 0)
                    && (self.i32((player + 80) + field::Hitbox_mode) != 0))
                    && ((self.i32(
                        (((other + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_type,
                    ) != 0)
                        || (self.i32(
                            (((other + field::Hitbox_volumes) + 48) + 16) + field::HitVolume_type,
                        ) != 0)))
                    && !(((self.u16(player + field::Hitbox_group) as i32) & 2) != 0)
                {
                    if (self.i16(other + field::Hitbox_id) as i32) == 0x2714 {
                        if self.hitVolumesOverlap(body, (other + field::Hitbox_volumes) + 0) != 0 {
                            self.checkCluster(other, player);
                        }
                    } else {
                        if (((self.u8(other + field::Hitbox_type) as i32) & 2) != 0)
                            && (self.i32((other + 80) + field::Hitbox_owner) == player)
                        {
                            i = i.wrapping_add(1);
                            continue 'cycle5;
                        }
                        if ((self.u8(player + field::Hitbox_faction) as i32)
                            == (self.u8(other + field::Hitbox_faction) as i32))
                            && (self.u8(player + field::Hitbox_faction) != 0)
                        {
                            i = i.wrapping_add(1);
                            continue 'cycle5;
                        }
                        matched2 = 0;
                        'cycle7: loop {
                            if self.i32(
                                (((other + field::Hitbox_volumes) + 0) + 16)
                                    + field::HitVolume_type,
                            ) != 0
                            {
                                matched2 = matched2
                                    + self.hitVolumesOverlap(
                                        (other + field::Hitbox_volumes) + 0,
                                        body,
                                    );
                            }
                            if !(matched2 != 0)
                                && (self.i32(
                                    (((other + field::Hitbox_volumes) + 48) + 16)
                                        + field::HitVolume_type,
                                ) != 0)
                            {
                                matched2 = matched2
                                    + self.hitVolumesOverlap(
                                        (other + field::Hitbox_volumes) + 48,
                                        body,
                                    );
                            }
                            if !(0 != 0) {
                                break 'cycle7;
                            }
                        }
                        if matched2 != 0 {
                            self.applyAttack(other, player);
                            if !(((self.u16(other + field::Hitbox_group) as i32) & 1) != 0) {
                                self.put_i32(other + field::Hitbox_lastContact, player);
                                self.put_i8(other + field::Hitbox_hitKind, 0);
                            }
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
            if !(self.i32(player + field::Hitbox_lastContact) != 0)
                && ((self
                    .i32((((player + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_type)
                    != 0)
                    || (self.i32(
                        (((player + field::Hitbox_volumes) + 48) + 16) + field::HitVolume_type,
                    ) != 0))
            {
                i = 0;
                'cycle8: while i < (self.i16(data::extraBoxCount) as i32) {
                    other = self.i32(self.i32(data::extraBoxes) + i * 4);
                    if (nearZ > self.f32(((other + 80) + field::Hitbox_position) + field::Vec4_z))
                        || (farZ
                            < self.f32(((other + 80) + field::Hitbox_position) + field::Vec4_z))
                    {
                        i = i.wrapping_add(1);
                        continue 'cycle8;
                    }
                    if (self.i32((other + 80) + field::Hitbox_mode) != 0)
                        && !(((self.u16(other + field::Hitbox_group) as i32) & 2) != 0)
                    {
                        matched2 = 0;
                        otherBody = other + field::Hitbox_body;
                        'cycle9: loop {
                            if self.i32(
                                (((player + field::Hitbox_volumes) + 0) + 16)
                                    + field::HitVolume_type,
                            ) != 0
                            {
                                matched2 = matched2
                                    + self.hitVolumesOverlap(
                                        (player + field::Hitbox_volumes) + 0,
                                        otherBody,
                                    );
                            }
                            if !(matched2 != 0)
                                && (self.i32(
                                    (((player + field::Hitbox_volumes) + 48) + 16)
                                        + field::HitVolume_type,
                                ) != 0)
                            {
                                matched2 = matched2
                                    + self.hitVolumesOverlap(
                                        (player + field::Hitbox_volumes) + 48,
                                        otherBody,
                                    );
                            }
                            if !(0 != 0) {
                                break 'cycle9;
                            }
                        }
                        if matched2 != 0 {
                            self.playerHit(player, other);
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            i = first;
            'cycle10: while i < count {
                other = self.i32(self.i32(data::hitboxes) + i * 4);
                otherBody = other + field::Hitbox_body;
                if nearZ > self.f32(((other + 80) + field::Hitbox_position) + field::Vec4_z) {
                    i = i.wrapping_add(1);
                    continue 'cycle10;
                }
                if farZ < self.f32(((other + 80) + field::Hitbox_position) + field::Vec4_z) {
                    break 'cycle10;
                }
                if (self.i16(other + field::Hitbox_id) as i32) == 0x4e20 {
                    i = i.wrapping_add(1);
                    continue 'cycle10;
                }
                if (((!(self.i32(player + field::Hitbox_contactActor) != 0)
                    && !(self.i32(other + field::Hitbox_contactActor) != 0))
                    && (self.i32((player + 80) + field::Hitbox_mode) != 0))
                    && (self.i32((other + 80) + field::Hitbox_mode) != 0))
                    && (self.hitVolumesOverlap(otherBody, body) != 0)
                {
                    self.bodyContact(player, other);
                }
                i = i.wrapping_add(1);
            }
            slot = slot.wrapping_add(1);
        }
        boxIndex = 0;
        'cycle11: while boxIndex < (self.i16(data::hitboxCount) as i32) {
            box_ = self.i32(self.i32(data::hitboxes) + boxIndex * 4);
            nearZ = self.f32(((box_ + 80) + field::Hitbox_position) + field::Vec4_z)
                - self.f32(data::hitboxRange);
            farZ = self.f32(((box_ + 80) + field::Hitbox_position) + field::Vec4_z)
                + self.f32(data::hitboxRange);
            body = box_ + field::Hitbox_body;
            if (self.i32((((box_ + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_type) != 0)
                || (self.i32((((box_ + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_type)
                    != 0)
            {
                i = 0;
                'cycle12: while i < (self.i16(data::hitboxCount) as i32) {
                    other = self.i32(self.i32(data::hitboxes) + i * 4);
                    otherBody = other + field::Hitbox_body;
                    if (other == box_)
                        || !((self.f32(((other + 80) + field::Hitbox_position) + field::Vec4_z)
                            >= nearZ)
                            && (self.f32(((other + 80) + field::Hitbox_position) + field::Vec4_z)
                                <= farZ))
                    {
                        i = i.wrapping_add(1);
                        continue 'cycle12;
                    }
                    if ((self
                        .i32((((other + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_type)
                        != 0)
                        || (self.i32(
                            (((other + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_type,
                        ) != 0))
                        && !(self.i32((other + 80) + field::Hitbox_mode) != 0)
                    {
                        i = i.wrapping_add(1);
                        continue 'cycle12;
                    }
                    if (((self.i16(other + field::Hitbox_id) as i32) >= 10000)
                        && ((self.i16(other + field::Hitbox_id) as i32) <= (0x4e20 - 1)))
                        && ((self.i16(other + field::Hitbox_id) as i32) != 0x2722)
                    {
                        i = i.wrapping_add(1);
                        continue 'cycle12;
                    }
                    if ((self.i8(other + field::Hitbox_contactKind) as i32) == 1)
                        && (self.i32(other + field::Hitbox_contactActor) != 0)
                    {
                        i = i.wrapping_add(1);
                        continue 'cycle12;
                    }
                    if (self.i16(box_ + field::Hitbox_id) as i32) == 0x2714 {
                        if self.hitVolumesOverlap(body, (other + field::Hitbox_volumes) + 0) != 0 {
                            self.checkCluster(box_, other);
                        }
                        i = i.wrapping_add(1);
                        continue 'cycle12;
                    }
                    if (((self.u8(box_ + field::Hitbox_type) as i32) & 2) != 0)
                        && (self.i32((box_ + 80) + field::Hitbox_owner) == other)
                    {
                        i = i.wrapping_add(1);
                        continue 'cycle12;
                    }
                    if ((self.u8(other + field::Hitbox_faction) != 0)
                        || (self.u8(box_ + field::Hitbox_faction) != 0))
                        || (((self.u8(box_ + field::Hitbox_type) as i32) & 1) != 0)
                    {
                        hits = 0;
                        'cycle13: loop {
                            if self.i32(
                                (((box_ + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_type,
                            ) != 0
                            {
                                hits = hits
                                    + self.hitVolumesOverlap(
                                        (box_ + field::Hitbox_volumes) + 0,
                                        otherBody,
                                    );
                            }
                            if !(hits != 0)
                                && (self.i32(
                                    (((box_ + field::Hitbox_volumes) + 48) + 16)
                                        + field::HitVolume_type,
                                ) != 0)
                            {
                                hits = hits
                                    + self.hitVolumesOverlap(
                                        (box_ + field::Hitbox_volumes) + 48,
                                        otherBody,
                                    );
                            }
                            if !(0 != 0) {
                                break 'cycle13;
                            }
                        }
                        if hits != 0 {
                            self.applyAttack(box_, other);
                            if !(((self.u16(box_ + field::Hitbox_group) as i32) & 1) != 0) {
                                self.put_i32(box_ + field::Hitbox_lastContact, other);
                                self.put_i8(box_ + field::Hitbox_hitKind, 0);
                                break 'cycle12;
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
                i = 0;
                'cycle14: while i < (self.i16(data::extraBoxCount) as i32) {
                    other = self.i32(self.i32(data::extraBoxes) + i * 4);
                    otherBody = other + field::Hitbox_body;
                    if (self.f32(((other + 80) + field::Hitbox_position) + field::Vec4_z) >= nearZ)
                        && (self.f32(((other + 80) + field::Hitbox_position) + field::Vec4_z)
                            <= farZ)
                    {
                        hits = 0;
                        'cycle15: loop {
                            if self.i32(
                                (((box_ + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_type,
                            ) != 0
                            {
                                hits = hits
                                    + self.hitVolumesOverlap(
                                        (box_ + field::Hitbox_volumes) + 0,
                                        otherBody,
                                    );
                            }
                            if !(hits != 0)
                                && (self.i32(
                                    (((box_ + field::Hitbox_volumes) + 48) + 16)
                                        + field::HitVolume_type,
                                ) != 0)
                            {
                                hits = hits
                                    + self.hitVolumesOverlap(
                                        (box_ + field::Hitbox_volumes) + 48,
                                        otherBody,
                                    );
                            }
                            if !(0 != 0) {
                                break 'cycle15;
                            }
                        }
                        if hits != 0 {
                            self.applyAttack(box_, other);
                            if !(((self.u16(box_ + field::Hitbox_group) as i32) & 1) != 0) {
                                self.put_i32(box_ + field::Hitbox_lastContact, other);
                                self.put_i8(box_ + field::Hitbox_hitKind, 0);
                                break 'cycle14;
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            i = 0;
            'cycle16: while i < (self.i16(data::hitboxCount) as i32) {
                other = self.i32(self.i32(data::hitboxes) + i * 4);
                otherBody = other + field::Hitbox_body;
                if ((other == box_) || (self.i32(other + field::Hitbox_contactActor) != 0))
                    || !((self.f32(((other + 80) + field::Hitbox_position) + field::Vec4_z)
                        >= nearZ)
                        && (self.f32(((other + 80) + field::Hitbox_position) + field::Vec4_z)
                            <= farZ))
                {
                    i = i.wrapping_add(1);
                    continue 'cycle16;
                }
                if (self.i32((((other + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_type)
                    != 0)
                    || (self
                        .i32((((other + field::Hitbox_volumes) + 0) + 16) + field::HitVolume_type)
                        != 0)
                {
                    if ((self.i8(box_ + field::Hitbox_contactKind) as i32) == 1)
                        && (self.i32(box_ + field::Hitbox_contactActor) != 0)
                    {
                        i = i.wrapping_add(1);
                        continue 'cycle16;
                    }
                    if (((self.i16(box_ + field::Hitbox_id) as i32) >= 10000)
                        && ((self.i16(box_ + field::Hitbox_id) as i32) <= (0x4e20 - 1)))
                        && ((self.i16(box_ + field::Hitbox_id) as i32) != 0x2722)
                    {
                        i = i.wrapping_add(1);
                        continue 'cycle16;
                    }
                    if (self.i16(other + field::Hitbox_id) as i32) == 0x2714 {
                        if self.hitVolumesOverlap(body, (other + field::Hitbox_volumes) + 0) != 0 {
                            self.checkCluster(other, box_);
                        }
                        i = i.wrapping_add(1);
                        continue 'cycle16;
                    }
                    if (((self.u8(other + field::Hitbox_type) as i32) & 2) != 0)
                        && (self.i32((other + 80) + field::Hitbox_owner) == box_)
                    {
                        i = i.wrapping_add(1);
                        continue 'cycle16;
                    }
                    if (((self.u8(box_ + field::Hitbox_faction) != 0)
                        || (self.u8(other + field::Hitbox_faction) != 0))
                        || (((self.u8(other + field::Hitbox_type) as i32) & 1) != 0))
                        || (((self.i16(other + field::Hitbox_id) as i32) > 10000)
                            && ((self.i16(other + field::Hitbox_id) as i32) <= 0x752e))
                    {
                        hits = 0;
                        'cycle17: loop {
                            if self.i32(
                                (((other + field::Hitbox_volumes) + 0) + 16)
                                    + field::HitVolume_type,
                            ) != 0
                            {
                                hits = hits
                                    + self.hitVolumesOverlap(
                                        (other + field::Hitbox_volumes) + 0,
                                        body,
                                    );
                            }
                            if !(hits != 0)
                                && (self.i32(
                                    (((other + field::Hitbox_volumes) + 48) + 16)
                                        + field::HitVolume_type,
                                ) != 0)
                            {
                                hits = hits
                                    + self.hitVolumesOverlap(
                                        (other + field::Hitbox_volumes) + 48,
                                        body,
                                    );
                            }
                            if !(0 != 0) {
                                break 'cycle17;
                            }
                        }
                        if hits != 0 {
                            self.applyAttack(other, box_);
                            if !(((self.u16(other + field::Hitbox_group) as i32) & 1) != 0) {
                                self.put_i32(other + field::Hitbox_lastContact, box_);
                                self.put_i8(other + field::Hitbox_hitKind, 0);
                                break 'cycle16;
                            }
                        }
                    }
                }
                if !(self.i32(box_ + field::Hitbox_contactActor) != 0)
                    && !(self.i32(other + field::Hitbox_contactActor) != 0)
                {
                    if ((((self.i16(box_ + field::Hitbox_id) as i32) >= 10000)
                        && ((self.i16(box_ + field::Hitbox_id) as i32) <= 0x752e))
                        && ((self.i16(other + field::Hitbox_id) as i32) >= 10000))
                        && ((self.i16(other + field::Hitbox_id) as i32) < (0x752e + 1))
                    {
                        i = i.wrapping_add(1);
                        continue 'cycle16;
                    }
                    if self.hitVolumesOverlap(otherBody, body) != 0 {
                        self.bodyContact(box_, other);
                    }
                }
                i = i.wrapping_add(1);
            }
            boxIndex = boxIndex.wrapping_add(1);
        }
    }
}
