use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn initialize_items(&mut self) -> Result<()> {
        self.request(
            op::ItemDefinitions,
            [
                data::ITEM_DEFINITIONS,
                data::ACTIONS,
                data::BINDINGS,
                448 / 8,
            ],
        )?;
        self.request(
            op::ItemTables,
            [
                data::ITEM_DEFAULTS,
                data::ITEM_LIMITS,
                data::ITEM_MENU,
                data::ITEM_ICONS,
            ],
        )?;
        Ok(())
    }

    pub(super) fn reset_door_locks(&mut self) -> Result<()> {
        self.request(
            op::ResetDoorLocks,
            [self.ram.read::<u32>(data::KEY_DOORS)?, 0, 0, 0],
        )?;
        Ok(())
    }

    pub(super) fn use_item(&mut self, actor: u32, enemy: u32, tick: u32) -> Result<i32> {
        self.with_frame(32, |this, frame_base| {
            let context = frame_base;
            this.put(
                context,
                [
                    this.ram
                        .read::<u32>(this.ram.read::<u32>(data::MISSION)? + 60)?,
                    this.ram.read::<u32>(data::KEY_DOORS)?,
                ],
            )?;
            this.put(
                context + 8,
                [
                    (this
                        .ram
                        .read::<i8>(this.ram.read::<u32>(data::ITEM_MANAGER)? + 52)?)
                        as i32,
                    this.ram.read::<i8>(data::CURRENT_AREA)? as i32,
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as i32,
                ],
            )?;
            match this.request(op::DispatchItem, [actor, context, enemy, tick])? {
                90 => {
                    this.callback(this.ram.read::<u32>(actor + 780)?, actor)?;
                }
                84 => {
                    this.change_equipment_action(actor)?;
                }
                44 => {
                    this.play_item_alert(actor, this.ram.read::<u8>(actor + 915)? as i16)?;
                    return Ok(0);
                }
                _ => {
                    return Ok(0);
                }
            }
            this.put(
                this.ram.read::<u32>(data::ITEM_MANAGER)? + 52,
                this.ram
                    .read::<i8>(this.ram.read::<u32>(data::ITEM_MANAGER)? + 52)?
                    + 1,
            )?;
            Ok(1)
        })
    }

    pub(super) fn use_actor_item(&mut self, actor: u32) -> Result<i32> {
        self.use_item(actor, 0, 0)
    }

    pub(super) fn use_watchman_shuriken(&mut self, actor: u32, tick: u32) -> Result<i32> {
        self.use_item(actor, 2, tick)
    }

    pub(super) fn use_enemy_item(&mut self, actor: u32) -> Result<i32> {
        self.use_item(actor, 1, 0)
    }

    pub(super) fn reset_inventory(&mut self, player: i32) -> Result<()> {
        self.request(
            op::ResetInventory,
            [
                data::LOADOUTS + (player as u32) * 56,
                data::INVENTORY_STORAGE + 112 + (player as u32) * 268,
                0,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn setup_loadout(&mut self, player: i32, reset: i32) -> Result<()> {
        let bag = data::LOADOUTS + (player as u32) * 56;
        self.request(
            op::SetupLoadout,
            [
                bag,
                data::EXTRA_ITEMS + (player as u32) * 30,
                reset as u32,
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
            ],
        )?;
        Ok(())
    }

    pub(super) fn give_starting_items(&mut self, player: i32) -> Result<()> {
        self.request(
            op::StartingItems,
            [
                data::LOADOUTS + (player as u32) * 56,
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                0,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn store_equipment(&mut self, player: i32) -> Result<()> {
        self.request(
            op::StoreItems,
            [
                data::LOADOUTS + (player as u32) * 56,
                data::INVENTORY_STORAGE + 112 + (player as u32) * 268,
                1,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn save_inventory(&mut self, player: i32) -> Result<()> {
        self.request(
            op::SaveInventory,
            [
                data::INVENTORY_STORAGE + 112 + (player as u32) * 268,
                data::PROGRESS
                    + 12
                    + ((self
                        .ram
                        .read::<u16>(data::MISSION_STATS + (player as u32) * 28 + 16)?)
                        as u32)
                        * 68,
                0,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn grant_all_items(&mut self) -> Result<()> {
        self.request(op::GrantItems, [data::PROGRESS, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn play_item_flash(&mut self, body: u32, position: u32) -> Result<()> {
        self.play_item_sound(body, 18, 3, 10)?;
        self.create_item_light(position)?;
        Ok(())
    }

    pub(super) fn charm(&mut self, mut ops: u32, data: u32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let item: u32 = data;
            let work: u32 = this.ram.read::<u32>(data::SPRITE_BUFFER)?;
            let hooks = frame_base;
            this.put(
                hooks,
                [
                    call::EMPTY_TASK,
                    call::UPDATE_REVIVAL_CONTACT,
                    call::BOUNCE_REVIVAL_ITEM,
                    call::LAND_REVIVAL_ITEM,
                    this.ram.read::<u32>(data::ITEM_MANAGER)? + 54,
                    work + 1656,
                ],
            )?;
            this.put(hooks + 24, this.ram.read::<f32>(data::HEIGHT_MAP_SPACING)?)?;
            this.put(
                hooks + 28,
                this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
            )?;
            loop {
                match this.request(ops, [item, hooks, 0, 0])? {
                    0 => {
                        return Ok(());
                    }
                    1 => {
                        this.draw_item_model(item)?;
                        return Ok(());
                    }
                    2 => {
                        this.register_world_item(item)?;
                        this.play_actor_sound(9, item)?;
                        ops = op::CharmEffect;
                    }
                    3 => {
                        this.spawn_change_effect(
                            item + 304,
                            this.ram.read::<i16>(item + 704 + 2)? as i32,
                        )?;
                        ops = op::CharmStarted;
                    }
                    4 => {
                        this.unregister_world_item(item)?;
                        return Ok(());
                    }
                    5 => {
                        this.unregister_world_item(item)?;
                        ops = op::CharmRetire;
                    }
                    _ => {
                        return Err(this.failure(text::INVALID_REVIVAL_CHARM_EVENT, ops));
                    }
                }
            }
        })
    }

    pub(super) fn setup_items(&mut self) -> Result<()> {
        self.put(data::BINDINGS, [0x279bf0, call::STOP_HOOK])?;
        self.put(data::BINDINGS + 8, [0x27acf0, call::LAUNCH_HOOK])?;
        self.put(data::BINDINGS + 16, [2601200, call::THROW_IRON_SPIKE])?;
        self.put(data::BINDINGS + 24, [0x27c140, call::ARM_MINE])?;
        self.put(data::BINDINGS + 32, [0x27c420, call::PLACE_EXPLOSIVE])?;
        self.put(data::BINDINGS + 40, [0x27c560, call::LAUNCH_FIREWORKS])?;
        self.put(data::BINDINGS + 48, [0x27ccb0, call::PLACE_POWDER_BOX])?;
        self.put(data::BINDINGS + 56, [0x27ce00, call::ARM_POWDER_BOX])?;
        self.put(data::BINDINGS + 64, [0x27d250, call::PLACE_TRAP])?;
        self.put(data::BINDINGS + 72, [0x27d3b0, call::OPEN_TRAP])?;
        self.put(data::BINDINGS + 80, [0x27d840, call::PLACE_COLORED_RICE])?;
        self.put(data::BINDINGS + 88, [0x27d970, call::LAND_COLORED_RICE])?;
        self.put(data::BINDINGS + 96, [0x27da70, call::BREAK_EGG])?;
        self.put(data::BINDINGS + 104, [0x27dd90, call::TOSS_POTION])?;
        self.put(data::BINDINGS + 112, [0x27dfb0, call::LAND_POTION])?;
        self.put(data::BINDINGS + 120, [0x27e9f0, call::LAND_SHURIKEN])?;
        self.put(data::BINDINGS + 128, [0x27ec40, call::THROW_SHURIKEN])?;
        self.put(data::BINDINGS + 136, [0x27f320, call::DEFLECT_SHURIKEN])?;
        self.put(data::BINDINGS + 144, [0x27f590, call::LAND_NEEDLE])?;
        self.put(data::BINDINGS + 152, [0x27f710, call::DEFLECT_NEEDLE])?;
        self.put(data::BINDINGS + 160, [0x27f840, call::THROW_NEEDLE])?;
        self.put(data::BINDINGS + 168, [0x27feb0, call::HIT_DART])?;
        self.put(data::BINDINGS + 176, [0x280010, call::FIRE_BLOWPIPE])?;
        self.put(data::BINDINGS + 184, [0x280790, call::LAND_MAGAZINE])?;
        self.put(data::BINDINGS + 192, [0x280910, call::BOUNCE_MAGAZINE])?;
        self.put(data::BINDINGS + 200, [2624000, call::TOSS_MAGAZINE])?;
        self.put(data::BINDINGS + 208, [0x281090, call::FIRE_BAMBOO_GUN])?;
        self.put(data::BINDINGS + 216, [0x281c90, call::BOUNCE_PINWHEEL])?;
        self.put(data::BINDINGS + 224, [0x281d60, call::LAND_PINWHEEL])?;
        self.put(data::BINDINGS + 232, [0x281f20, call::LAUNCH_PINWHEEL])?;
        self.put(data::BINDINGS + 240, [0x282480, call::THROW_SMOKE_BOMB])?;
        self.put(data::BINDINGS + 248, [0x282a60, call::BOUNCE_SMOKE_BOMB])?;
        self.put(data::BINDINGS + 256, [0x282b60, call::LAND_SMOKE_BOMB])?;
        self.put(data::BINDINGS + 264, [0x282f40, call::THROW_FLASH_BOMB])?;
        self.put(data::BINDINGS + 272, [0x283520, call::LAND_FLASH_BOMB])?;
        self.put(data::BINDINGS + 280, [0x283ce0, call::LAND_GRENADE])?;
        self.put(data::BINDINGS + 288, [0x284350, call::THROW_GRENADE])?;
        self.put(data::BINDINGS + 296, [0x284d20, call::LAND_BAIT])?;
        self.put(data::BINDINGS + 304, [0x284fd0, call::BOUNCE_BAIT])?;
        self.put(data::BINDINGS + 312, [0x2850f0, call::THROW_BAIT])?;
        self.put(data::BINDINGS + 320, [0x2855e0, call::LAND_DOG_WHISTLE])?;
        self.put(data::BINDINGS + 328, [0x285970, call::TOSS_DOG_WHISTLE])?;
        self.put(data::BINDINGS + 336, [0x285d00, call::LAND_CALTROP])?;
        self.put(data::BINDINGS + 344, [0x286040, call::BOUNCE_CALTROP])?;
        self.put(data::BINDINGS + 352, [0x286210, call::SCATTER_CALTROP])?;
        self.put(data::BINDINGS + 360, [0x2868e0, call::THROW_WORLD_ITEM])?;
        self.put(data::BINDINGS + 368, [0x286db0, call::LAND_KEY])?;
        self.put(data::BINDINGS + 376, [0x286f10, call::SETTLE_WORLD_ITEM])?;
        self.put(data::BINDINGS + 384, [0x287690, call::BOUNCE_GRENADE])?;
        self.put(data::BINDINGS + 392, [0x287d00, call::BOUNCE_WORLD_ITEM])?;
        self.put(data::BINDINGS + 400, [0x287fc0, call::HOLD_WORLD_ITEM])?;
        self.put(data::BINDINGS + 408, [0x28b840, call::THROW_SPREAD_SHOT])?;
        self.put(data::BINDINGS + 416, [0x28be60, call::HIT_SPREAD_SHOT])?;
        self.put(data::BINDINGS + 424, [0x28c850, call::USE_REVIVAL_ITEM])?;
        self.put(data::BINDINGS + 432, [0x28cc80, call::BOUNCE_REVIVAL_ITEM])?;
        self.put(data::BINDINGS + 440, [0x28ce20, call::LAND_REVIVAL_ITEM])?;
        Ok(())
    }
}
