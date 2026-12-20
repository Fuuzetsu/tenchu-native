use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn start(&mut self, kind: i32, done: u32, value: i32) -> Result<u32> {
        self.with_frame(16, |this, frame_base| {
            let init = frame_base;
            this.put(
                init,
                [
                    this.ram.read::<u32>(data::UPDATES + (kind as u32) * 4)?,
                    data::ONLINE_VERSUS_ART,
                    data::ONLINE_MISSION_ART,
                ],
            )?;
            this.request(op::StartBanner, [kind as u32, done, value as u32, init])
        })
    }

    pub(super) fn start_versus_intro(&mut self, done: u32) -> Result<u32> {
        self.start(0, done, 0)
    }

    pub(super) fn start_versus_verdict(&mut self, done: u32) -> Result<u32> {
        let task: u32 = self.start(1, done, 0)?;
        self.change_game_mode(11)?;
        Ok(task)
    }

    pub(super) fn start_versus_results(&mut self, done: u32) -> Result<u32> {
        let task: u32 = self.start(6, done, 0)?;
        self.change_game_mode(11)?;
        Ok(task)
    }

    pub(super) fn start_mission_intro(&mut self, done: u32) -> Result<u32> {
        self.start(3, done, 0)
    }

    pub(super) fn start_mission_verdict(&mut self, done: u32, verdict: i32) -> Result<u32> {
        self.start(7, done, verdict)
    }

    pub(super) fn start_round_intro(&mut self, done: u32, round: i32) -> Result<u32> {
        self.start(4, done, round)
    }

    pub(super) fn start_time_up(&mut self, done: u32) -> Result<u32> {
        self.start(5, done, 0)
    }

    pub(super) fn banner(&mut self, data: u32, kind: i32, draw: bool, init: bool) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let scene = frame_base;
            this.put(
                scene,
                [
                    this.ram.read::<u32>(data::STAGE_SIGNALS)?,
                    this.ram.read::<i32>(data::SESSION_INTERRUPTED)? as u32,
                ],
            )?;
            let value1 = u32::from((kind == 2) && (this.is_session_host()? != 0));
            this.put(
                scene + 8,
                [
                    value1,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                    data::VERSUS_RECORD + 13,
                    data::HIDE_OVERLAY,
                    this.ram.read::<u32>(data::PRESSED_BUTTONS)?
                        | this.ram.read::<u32>(data::PRESSED_BUTTONS + 4)?,
                    data::GAME_FLAGS,
                    this.ram.read::<u32>(data::CONFIRM_BUTTON)?,
                    this.ram.read::<u32>(data::CANCEL_BUTTON)?,
                    data::PROMPT_READY,
                    data::DEBUG_TEXT,
                    u32::from((this.ram.read::<u16>(data::GAME_LANGUAGE)? as i32) == 0),
                    this.ram.read::<u32>(data::ALTERNATE + (kind as u32) * 4)?,
                    call::UPDATE_VERSUS_RESULTS,
                ],
            )?;
            let cue: u32 = this.request(
                op::MatchBanner,
                [
                    data,
                    kind as u32,
                    scene,
                    if init { 2 } else { u32::from(draw) },
                ],
            )?;
            'switch: {
                match cue {
                    1 => {
                        this.change_game_mode(11)?;
                    }
                    2 => {
                        let window = frame_base + 64;
                        this.put(window, 0i32)?;
                        this.put(window + 4, [48i16, 184, 544, 112])?;
                        this.put(window + 12, 0x4ffffff_i32)?;
                        let value2 = this.dialog_open_message_window(window, data::PROMPT_READY)?;
                        this.put(data::PROMPT, value2)?;
                        break 'switch;
                    }
                    3 => {
                        this.close_message_window(this.ram.read::<u32>(data::PROMPT)?)?;
                    }
                    _ => {}
                }
            }
            Ok(())
        })
    }

    pub(super) fn setup_banners(&mut self) -> Result<()> {
        self.put(
            data::UPDATES,
            [
                call::UPDATE_VERSUS_INTRO,
                call::UPDATE_VERSUS_VERDICT,
                call::UPDATE_ONLINE_VERDICT,
                call::UPDATE_MISSION_INTRO,
                call::UPDATE_ROUND_INTRO,
                call::UPDATE_TIME_UP,
                call::INIT_VERSUS_RESULTS,
                call::UPDATE_MISSION_VERDICT,
            ],
        )?;
        self.put(
            data::ALTERNATE,
            [
                call::DRAW_VERSUS_INTRO,
                call::DRAW_VERSUS_VERDICT,
                call::DRAW_VERSUS_VERDICT,
                call::DRAW_MISSION_INTRO,
                call::DRAW_ROUND_INTRO,
                call::DRAW_TIME_UP,
                call::DRAW_VERSUS_RESULTS,
                call::DRAW_MISSION_VERDICT,
            ],
        )?;
        Ok(())
    }
}
