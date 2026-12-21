//! «Специальные возможности»: what the window follows for those who need it. The system's own accessibility settings
//! (read in `os`) are followed by themselves; what is picked in the section is kept in the settings and wins over
//! them. Worked out here, with no window: `ui::follow` and `ui::Look` put it in, `view` draws the section and the
//! welcome that says once what the system has on.

pub mod view;

use crate::game::prefs;
use crate::ui::TEXT_STEPS;
use serde_json::Value;
use std::path::Path;

/// How long a message at the bottom of the window stays, in seconds: plain, and with a button to undo.
const MESSAGE: f64 = 5.0;
const MESSAGE_UNDO: f64 = 10.0;

/// What the system has on, as read at start and whenever the window is come back to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct System {
    pub calm: bool,          // no animations
    pub contrast: bool,      // high contrast
    pub text: f32,           // its text this much bigger than usual (1.0: as usual)
    pub notice: Option<u32>, // how long its notifications stay, in seconds
    pub reader: bool,        // a screen reader runs
    pub keys: bool,          // help with the keys or the mouse (sticky keys, mouse keys…): only for `Access::needs`
}

impl Default for System {
    fn default() -> System {
        System { calm: false, contrast: false, text: 1.0, notice: None, reader: false, keys: false }
    }
}

/// What the welcome lists as on in the system, each with a tick to use it in Modivi.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Found {
    Contrast,
    Text(u32), // per cent
    Calm,
    Notices(u32), // seconds
}

impl System {
    pub fn read() -> System {
        use crate::os;
        System { calm: os::calm(), contrast: os::high_contrast(), text: os::text_scale(), notice: os::notice_secs(), reader: os::screen_reader(), keys: os::key_help() }
    }

    /// The step of `TEXT_STEPS` nearest the system's text size, the bigger one when halfway (125 % gives 130 %).
    pub fn text_step(&self) -> usize {
        let far = |k: usize| (TEXT_STEPS[k] - self.text).abs();
        (0..TEXT_STEPS.len()).rev().min_by(|&a, &b| far(a).total_cmp(&far(b))).unwrap_or(0)
    }

    /// What is on in the system, apart from the theme and a screen reader (that one is only told about). The
    /// notifications count when they stay longer than Modivi's own messages.
    pub fn found(&self) -> Vec<Found> {
        let mut found = Vec::new();
        if self.contrast {
            found.push(Found::Contrast);
        }
        if self.text_step() > 0 {
            found.push(Found::Text((self.text * 100.0).round() as u32));
        }
        if self.calm {
            found.push(Found::Calm);
        }
        if let Some(secs) = self.longer() {
            found.push(Found::Notices(secs));
        }
        found
    }

    /// The system's notifications stay longer than Modivi's plain messages: for so many seconds.
    pub fn longer(&self) -> Option<u32> {
        self.notice.filter(|&s| f64::from(s) > MESSAGE)
    }

    /// Whether anything of it is on: only then is there a welcome.
    pub fn any(&self) -> bool {
        self.reader || !self.found().is_empty()
    }
}

/// As the system says, or always on, or always off.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Follow {
    #[default]
    System,
    On,
    Off,
}

impl Follow {
    fn of(v: &Value) -> Follow {
        match v.as_str() {
            Some("on") => Follow::On,
            Some("off") => Follow::Off,
            _ => Follow::System,
        }
    }

    fn json(self) -> Value {
        match self {
            Follow::System => Value::Null,
            Follow::On => "on".into(),
            Follow::Off => "off".into(),
        }
    }

    /// On or off, the system's `on` deciding when it is followed.
    pub fn with(self, on: bool) -> bool {
        match self {
            Follow::System => on,
            Follow::On => true,
            Follow::Off => false,
        }
    }
}

/// What is picked in «Специальные возможности». The text size is the window's look (`ui::Look`), kept apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wish {
    pub contrast: Follow,
    pub calm: Follow,
    pub stay: bool,     // a message at the bottom stays until it is closed
    pub notices: bool,  // it stays as long as the system's notifications, when those stay longer
    pub welcomed: bool, // the welcome was shown
}

impl Default for Wish {
    fn default() -> Wish {
        Wish { contrast: Follow::System, calm: Follow::System, stay: false, notices: true, welcomed: false }
    }
}

impl Wish {
    pub fn load(root: &Path) -> Wish {
        let j = prefs::setting(root, prefs::ACCESS);
        Wish {
            contrast: Follow::of(&j["contrast"]),
            calm: Follow::of(&j["calm"]),
            stay: j["stay"].as_bool().unwrap_or(false),
            notices: j["notices"].as_bool().unwrap_or(true),
            welcomed: j["welcomed"].as_bool().unwrap_or(false),
        }
    }

    pub fn save(&self, root: &Path) {
        // Only what differs from the start: a settings file with nothing picked stays as it was.
        let mut j = serde_json::Map::new();
        for (key, value) in [("contrast", self.contrast.json()), ("calm", self.calm.json())] {
            if !value.is_null() {
                j.insert(key.into(), value);
            }
        }
        for (key, on, usual) in [("stay", self.stay, false), ("notices", self.notices, true), ("welcomed", self.welcomed, false)] {
            if on != usual {
                j.insert(key.into(), on.into());
            }
        }
        prefs::save_setting(root, prefs::ACCESS, if j.is_empty() { Value::Null } else { Value::Object(j) });
    }

    /// How long a message at the bottom stays, in seconds; None: until it is closed. `undo`: it has a button to undo.
    pub fn message_life(&self, system: &System, undo: bool) -> Option<f64> {
        let own = if undo { MESSAGE_UNDO } else { MESSAGE };
        let longer = system.longer().filter(|_| self.notices).map_or(0.0, f64::from);
        (!self.stay).then_some(own.max(longer))
    }

    /// Whether anything is picked to be on for good (not as the system says): contrast, less motion, messages that stay.
    pub fn picked(&self) -> bool {
        self.contrast == Follow::On || self.calm == Follow::On || self.stay
    }

    /// Whether the welcome is due: never shown, and the system has something on.
    pub fn welcome_due(&self, system: &System) -> bool {
        !self.welcomed && system.any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The system's text size goes to the nearest step; the welcome lists what is on, and nothing when nothing is.
    #[test]
    fn what_the_system_has_on() {
        let at = |text: f32| System { text, ..Default::default() }.text_step();
        assert_eq!([at(1.0), at(1.1), at(1.25), at(1.4), at(1.5), at(1.75), at(2.25)], [0, 1, 2, 3, 3, 4, 4]);
        let none = System::default();
        assert!(none.found().is_empty() && !none.any() && !Wish::default().welcome_due(&none));
        // Windows' own 5 seconds is not "longer"; the theme is not looked at at all.
        let five = System { notice: Some(5), ..Default::default() };
        assert!(!five.any());
        let some = System { contrast: true, text: 1.25, calm: true, notice: Some(30), reader: false, keys: false };
        assert_eq!(some.found(), [Found::Contrast, Found::Text(125), Found::Calm, Found::Notices(30)]);
        // A screen reader alone brings the welcome, with nothing to tick.
        let reader = System { reader: true, ..Default::default() };
        assert!(reader.found().is_empty() && Wish::default().welcome_due(&reader));
        // Help with the keys brings no welcome: there is nothing to tick in Modivi for it.
        assert!(!System { keys: true, ..Default::default() }.any());
        assert!(!Wish { welcomed: true, ..Default::default() }.welcome_due(&some));
    }

    /// A message lives 5 or 10 seconds, as long as the system's notifications if they stay longer (unless that is
    /// switched off), and for good with «Сообщения не исчезают сами».
    #[test]
    fn how_long_a_message_stays() {
        let system = System { notice: Some(30), ..Default::default() };
        let wish = Wish::default();
        assert_eq!((wish.message_life(&System::default(), false), wish.message_life(&System::default(), true)), (Some(5.0), Some(10.0)));
        assert_eq!(wish.message_life(&system, false), Some(30.0));
        assert_eq!(Wish { notices: false, ..wish }.message_life(&system, true), Some(10.0));
        assert_eq!(Wish { stay: true, ..wish }.message_life(&system, true), None);
        assert!(Follow::System.with(true) && !Follow::Off.with(true) && Follow::On.with(false));
    }

    /// What is picked is kept and read back; nothing picked leaves no key in the settings.
    #[test]
    fn picks_are_kept() {
        let root = crate::testkit::temp("access-wish");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        Wish::default().save(&root);
        assert!(prefs::setting(&root, prefs::ACCESS).is_null());
        let wish = Wish { contrast: Follow::On, calm: Follow::Off, stay: true, notices: false, welcomed: true };
        wish.save(&root);
        assert_eq!(Wish::load(&root), wish);
        let _ = std::fs::remove_dir_all(&root);
    }
}
