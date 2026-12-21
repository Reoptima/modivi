//! Hints the game does not give (where a block lies all over a world: `blocks.rs`; what lies in a container nobody opened
//! yet: `loot/`) are asked about first: once while the
//! world's window is open, each hint on its own (`hint_view.rs` asks; its main button waits a few seconds, as before
//! deleting: `ui::Waiting::Hints`). A creative or spectator world is not asked about: there is nothing to spoil. Fair play
//! has none of them.

use super::fair::Fair;

/// A hint the game does not give.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hint {
    Blocks, // where a block lies, all over the world
    Loot,   // what the game will put in a container nobody opened yet
}

/// Whether a hint may be given now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Gate {
    Open, // at once
    Ask,  // after the question
    Off,  // not at all: fair play
}

/// The hints said yes to while the window is open, and the question being asked.
#[derive(Default)]
pub(super) struct Hints {
    yes: Vec<Hint>,
    pub(super) asking: Option<(Hint, Option<f64>)>, // which, and since when (once the window shows it)
}

impl Hints {
    pub(super) fn gate(&self, fair: &Fair, h: Hint) -> Gate {
        if fair.on {
            Gate::Off
        } else if !fair.survival || self.yes.contains(&h) {
            Gate::Open
        } else {
            Gate::Ask
        }
    }

    /// Asks about `h`: from the frame that shows the question.
    pub(super) fn ask(&mut self, h: Hint) {
        self.asking = Some((h, None));
    }

    /// The answer to the question asked: a yes holds while the window is open. The hint said yes to.
    pub(super) fn answer(&mut self, yes: bool) -> Option<Hint> {
        let (h, _) = self.asking.take()?;
        if yes && !self.yes.contains(&h) {
            self.yes.push(h);
        }
        yes.then_some(h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Survival asks once, and a yes holds; a no asks again next time; creative gives at once; fair play never.
    #[test]
    fn asked_once_in_survival_never_in_fair_play() {
        let survival = Fair { survival: true, ..Default::default() };
        let mut h = Hints::default();
        assert_eq!(h.gate(&survival, Hint::Blocks), Gate::Ask);
        h.ask(Hint::Blocks);
        assert_eq!(h.answer(false), None);
        assert!(h.asking.is_none(), "the question closed");
        assert_eq!(h.gate(&survival, Hint::Blocks), Gate::Ask, "a no asks again");
        h.ask(Hint::Blocks);
        assert_eq!(h.answer(true), Some(Hint::Blocks));
        assert_eq!(h.gate(&survival, Hint::Blocks), Gate::Open, "a yes holds while the window is open");
        assert_eq!(h.answer(true), None, "nothing asked");
        assert_eq!(Hints::default().gate(&Fair::default(), Hint::Blocks), Gate::Open, "creative: nothing to spoil");
        assert_eq!(h.gate(&Fair { on: true, ..survival }, Hint::Blocks), Gate::Off, "fair play has no hints");
        assert_eq!(Hints::default().gate(&Fair { on: true, ..Default::default() }, Hint::Blocks), Gate::Off, "in creative either");
    }
}
