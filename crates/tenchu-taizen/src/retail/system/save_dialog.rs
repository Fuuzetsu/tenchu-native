use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn rememberNetworkOptions(&self) {
        self.put_i8(
            data::savedDifficulty,
            self.i8(data::profileData + field::SaveProfile_difficulty),
        );
        self.put_i8(
            data::savedMode,
            self.i8(data::profileData + field::SaveProfile_mode),
        );
        self.put_i8(
            data::savedBloodEffects,
            self.i8(data::profileData + field::SaveProfile_bloodEffects),
        );
    }
    pub(crate) fn restoreNetworkOptions(&self) {
        self.put_i8(
            data::profileData + field::SaveProfile_difficulty,
            self.i8(data::savedDifficulty),
        );
        self.put_i8(
            data::profileData + field::SaveProfile_mode,
            self.i8(data::savedMode),
        );
        self.put_i8(
            data::profileData + field::SaveProfile_bloodEffects,
            self.i8(data::savedBloodEffects),
        );
    }
}
