use horizon_mod_sdk::{
    Mod, Registration, game,
    input::{self, ScreenKind},
};

const TOTEM: &str = "minecraft:totem_of_undying";
const LEFTOVERS: [&str; 3] = ["minecraft:bowl", "minecraft:glass_bottle", "minecraft:bucket"];

#[derive(Clone)]
struct Held {
    slot: u32,
    main: Option<String>,
    off: Option<String>,
}

struct Move {
    slot: u32,
    from: u32,
    step: u8,
    wait: u8,
}

struct AutoRefill {
    last: Option<Held>,
    moving: Option<Move>,
}

fn find(item: &str, not: Option<u32>) -> Option<u32> {
    input::inventory()
        .into_iter()
        .find(|s| s.slot < 36 && Some(s.slot) != not && s.id == item)
        .map(|s| s.slot)
}

impl AutoRefill {
    // Pojarush only moves stacks through the off hand: in, over to the main hand, then restore.
    fn advance(&mut self, mut m: Move) {
        if m.wait > 0 {
            m.wait -= 1;
            self.moving = Some(m);
            return;
        }
        if m.step == 1 && game::selected_slot() == m.slot {
            input::swap_hands();
            m.step = 2;
            m.wait = 1;
            self.moving = Some(m);
        } else {
            let _ = input::swap_offhand(m.from);
        }
    }
}

impl Mod for AutoRefill {
    fn init() -> Result<(Self, Registration), String> {
        Ok((AutoRefill { last: None, moving: None }, Registration::new().on_tick()))
    }

    fn tick(&mut self, _tick: u64) {
        if !matches!(input::current_screen(), ScreenKind::Playing) {
            self.last = None;
            return;
        }
        if let Some(m) = self.moving.take() {
            self.last = None;
            self.advance(m);
            return;
        }
        let slot = game::selected_slot();
        let stacks = input::inventory();
        let at = |n: u32| stacks.iter().find(|s| s.slot == n).map(|s| s.id.clone());
        let now = Held { slot, main: at(slot), off: at(40) };
        let Some(before) = self.last.replace(now.clone()) else { return };
        if before.slot == slot
            && let Some(item) = before.main
            && now.main.as_ref() != Some(&item)
            && now.off.as_ref() != Some(&item)
            && now.main.as_deref().is_none_or(|left| LEFTOVERS.contains(&left))
            && let Some(from) = find(&item, Some(slot))
            && input::swap_offhand(from).is_ok()
        {
            self.moving = Some(Move { slot, from, step: 1, wait: 1 });
        } else if before.off.as_deref() == Some(TOTEM)
            && now.off.is_none()
            && now.main.as_deref() != Some(TOTEM)
            && let Some(from) = find(TOTEM, None)
        {
            let _ = input::swap_offhand(from);
        }
    }
}

horizon_mod_sdk::export_mod!(AutoRefill);
