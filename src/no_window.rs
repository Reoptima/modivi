//! What the player is told when Modivi's window does not open. On Windows, where Direct3D was tried too: which graphics card
//! and driver there are, what Windows said to OpenGL, and the one thing to do about it. All of it is asked only then, so a
//! usual start is no slower.

/// `error`: what `eframe` says of it.
#[cfg(not(windows))]
pub fn tell(error: &str) {
    crate::os::message(&t!("no_window-title"), &t!("no_window-text", error = error));
}

#[cfg(windows)]
pub use windows::tell;

#[cfg(windows)]
mod windows {
    use crate::os::graphics::{self, Adapter, OpenGl};
    use crate::os::{self, Press};
    use crate::screens::support;

    /// A maker of graphics cards by its number, or of virtual machines with a card of their own.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Maker {
        Card(&'static str, &'static str), // its name and the page with its drivers
        Machine(&'static str),
    }

    fn maker(card: &Adapter) -> Option<Maker> {
        Some(match card.id {
            Some((0x8086, _)) => Maker::Card("Intel", "https://www.intel.com/content/www/us/en/support/detect.html"),
            Some((0x10DE, _)) => Maker::Card("NVIDIA", "https://www.nvidia.com/drivers"),
            Some((0x1002 | 0x1022, _)) => Maker::Card("AMD", "https://www.amd.com/en/support/download/drivers.html"),
            Some((0x15AD, _)) => Maker::Machine("VMware"),
            Some((0x80EE, _)) => Maker::Machine("VirtualBox"),
            Some((0x1AB8, _)) => Maker::Machine("Parallels"),
            Some((0x1AF4 | 0x1B36 | 0x1234, _)) => Maker::Machine("QEMU"),
            Some((0x1414, _)) => Maker::Machine("Hyper-V"),
            _ if card.name.contains("Hyper-V") => Maker::Machine("Hyper-V"),
            _ => return None,
        })
    }

    /// What this computer says of itself, and what `eframe` said of the window.
    struct Seen {
        cards: Vec<Adapter>,
        remote: bool,
        gl: OpenGl,
        error: String,
        direct3d: String, // why the window did not open through Direct3D either
    }

    /// The version `egui` needs.
    fn enough(version: &str) -> bool {
        version.split('.').next().and_then(|n| n.parse().ok()).is_some_and(|n: u32| n >= 2)
    }

    /// The one thing to do, the likeliest reason first.
    fn advice(seen: &Seen) -> String {
        let card = seen.cards.first();
        match (&seen.gl, card, card.and_then(maker)) {
            (OpenGl::Is(version, _), ..) if enough(version) => t!("no_window-do-again"),
            _ if seen.remote => t!("no_window-do-remote"),
            (_, _, Some(Maker::Machine(name))) => t!("no_window-do-machine", machine = name),
            (_, Some(c), _) if c.problem != 0 => t!("no_window-do-broken", code = c.problem),
            (_, Some(c), Some(Maker::Card(name, _))) if c.basic => t!("no_window-do-install", maker = name),
            (_, _, Some(Maker::Card(name, _))) => t!("no_window-do-update", maker = name),
            _ => t!("no_window-do-update-any"),
        }
    }

    /// The card's line in the window: «Видеокарта: …, драйвер … от …».
    fn card_line(card: &Adapter) -> String {
        match card.date {
            Some(date) if !card.driver.is_empty() => {
                let [y, m, d, ..] = crate::time::civil(date);
                t!("no_window-card", name = &card.name, version = &card.driver, day = format!("{d:02}"), month = format!("{m:02}"), year = y.to_string())
            }
            _ => t!("no_window-card-bare", name = &card.name),
        }
    }

    fn error_line(seen: &Seen) -> String {
        match &seen.gl {
            OpenGl::Fails(call, 0) => t!("no_window-error-none", call = *call),
            OpenGl::Fails(call, code) => {
                // In the system's language, as the system says it; Rust adds the number in English.
                let said = std::io::Error::from_raw_os_error(*code).to_string();
                let said = said.split(" (os error").next().unwrap_or_default().trim_end_matches('.');
                t!("no_window-error", said = said, call = *call, code = code.to_string())
            }
            OpenGl::Is(version, _) if !enough(version) => t!("no_window-error-old", version = version),
            OpenGl::Is(..) => t!("no_window-error-other", error = &seen.error),
        }
    }

    fn words(seen: &Seen) -> String {
        let cards: Vec<String> = seen.cards.iter().map(card_line).collect();
        let facts = cards.into_iter().chain([error_line(seen)]).collect::<Vec<_>>().join("\n");
        [t!("no_window-why"), advice(seen), facts].join("\n\n")
    }

    /// The same for whoever mends Modivi: in English and by numbers, with nothing of the player's own.
    fn report(seen: &Seen) -> String {
        let mut lines = vec!["The window did not open.".to_string()];
        for c in &seen.cards {
            let id = c.id.map(|(maker, card)| format!(" ({maker:04x}:{card:04x})")).unwrap_or_default();
            let driver = if c.driver.is_empty() { "unknown" } else { &c.driver };
            let date = c.date.map(crate::time::civil).map(|[y, m, d, ..]| format!(" of {y:04}-{m:02}-{d:02}")).unwrap_or_default();
            let basic = if c.basic { ", Windows' basic driver" } else { "" };
            let problem = if c.problem == 0 { String::new() } else { format!(", problem code {}", c.problem) };
            lines.push(format!("Graphics card: {}{id}, driver {driver}{date}{basic}{problem}", c.name));
        }
        if seen.remote {
            lines.push("Remote session: yes".into());
        }
        lines.push(match &seen.gl {
            OpenGl::Fails(call, code) => format!("OpenGL: {call} failed, Windows error {code}{}", if *code < 0 { format!(" ({code:#010x})") } else { String::new() }),
            OpenGl::Is(version, card) => format!("OpenGL: {version} ({card})"),
        });
        lines.push(format!("eframe: {}", seen.error));
        lines.push(format!("Direct3D: {}", seen.direct3d));
        crate::own_crash::without_folders(&lines.join("\n"))
    }

    /// The form on GitHub with the report in it. The system opens no address longer than this: such a report the player
    /// puts there from the clipboard.
    fn form(report: &str) -> String {
        const LONGEST: usize = 2000;
        let empty = support::bug_url(&os::version(), None);
        let full = format!("{empty}&what={}", crate::net::enc(report));
        if full.len() > LONGEST { empty } else { full }
    }

    /// The buttons, and the number of the one Enter presses: the drivers' page, where it is the thing to do.
    fn buttons(seen: &Seen, words: &str) -> (Vec<(String, Press)>, usize) {
        let report = report(seen);
        let site = match seen.cards.first().and_then(maker) {
            Some(Maker::Card(name, url)) if !seen.remote => Some((t!("no_window-site", maker = name), Press::Open(url.into()))),
            _ => None,
        };
        let head = format!("Modivi {}, {}, {}", env!("CARGO_PKG_VERSION"), os::version(), std::env::consts::ARCH);
        let copied = format!("{}\n\n{words}\n\n{head}\n{report}", t!("no_window-title")).replace('\n', "\r\n");
        let default = if site.is_some() { 0 } else { 2 };
        let rest = [
            (t!("support-bug"), Press::Open(form(&report))),
            (t!("no_window-copy"), Press::Copy(copied, format!("{words}\n\n{}", t!("no_window-copied")))),
            (t!("common-close"), Press::Close),
        ];
        (site.into_iter().chain(rest).collect(), default)
    }

    /// `error`: what `eframe` says of the window with OpenGL. `direct3d`: why it did not open through Direct3D.
    pub fn tell(error: &str, direct3d: &str) {
        let seen = Seen { cards: graphics::adapters(), remote: graphics::remote(), gl: graphics::opengl(), error: error.trim().into(), direct3d: direct3d.into() };
        let words = words(&seen);
        let (buttons, default) = buttons(&seen, &words);
        if !os::ask("Modivi", &t!("no_window-title"), &words, buttons, default) {
            os::message(&t!("no_window-title"), &words);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const DAY: i64 = 86400;

        fn card(name: &str, id: (u16, u16)) -> Adapter {
            Adapter { name: name.into(), id: Some(id), driver: "9.17.10.4459".into(), date: Some(16_940 * DAY), ..Default::default() }
        }

        fn seen(cards: Vec<Adapter>, gl: OpenGl) -> Seen {
            Seen { cards, remote: false, gl, error: "Found no glutin configs. Error: not found".into(), direct3d: "libEGL.dll not loaded, Windows error 5".into() }
        }

        /// Each reason has its own advice, and the likelier one is told where two are there.
        #[test]
        fn one_thing_to_do() {
            let intel = || card("Intel(R) HD Graphics 3000", (0x8086, 0x0116));
            let fails = || OpenGl::Fails("wglCreateContext", 2000);
            let old = || OpenGl::Is("1.1.0".into(), "GDI Generic".into());
            assert_eq!(advice(&seen(vec![intel()], fails())), t!("no_window-do-update", maker = "Intel"));
            assert_eq!(advice(&seen(vec![intel(), card("NVIDIA", (0x10DE, 1))], old())), t!("no_window-do-update", maker = "Intel"), "the card that shows the screen");
            assert_eq!(advice(&seen(vec![Adapter { basic: true, ..intel() }], old())), t!("no_window-do-install", maker = "Intel"));
            assert_eq!(advice(&seen(vec![Adapter { problem: 43, ..intel() }], fails())), t!("no_window-do-broken", code = 43));
            assert_eq!(advice(&Seen { remote: true, ..seen(vec![intel()], old()) }), t!("no_window-do-remote"));
            assert_eq!(advice(&seen(vec![card("VMware SVGA 3D", (0x15AD, 0x0405))], old())), t!("no_window-do-machine", machine = "VMware"));
            assert_eq!(advice(&seen(vec![Adapter { name: "Microsoft Hyper-V Video".into(), ..Default::default() }], old())), t!("no_window-do-machine", machine = "Hyper-V"));
            assert_eq!(advice(&seen(vec![], fails())), t!("no_window-do-update-any"));
            assert_eq!(advice(&seen(vec![intel()], OpenGl::Is("4.6.0 - Build 32.0".into(), "Intel(R) Graphics".into()))), t!("no_window-do-again"));
        }

        /// The card, its driver with its date and the system's own error are in the window, in what is copied and in the form;
        /// a card without a driver leaves no empty places.
        #[test]
        fn everything_is_named() {
            let s = seen(vec![card("Intel(R) HD Graphics 3000", (0x8086, 0x0116)), Adapter { name: "Spare".into(), problem: 31, ..Default::default() }], OpenGl::Fails("wglCreateContext", 2000));
            let shown = words(&s);
            for part in ["Intel(R) HD Graphics 3000", "9.17.10.4459", "2016", "Spare", "wglCreateContext", "2000"] {
                assert!(shown.contains(part), "{part} in\n{shown}");
            }
            assert!(!shown.contains("glutin") && !shown.contains("libEGL"), "not the errors for whoever mends it: {shown}");
            assert_eq!(
                report(&s),
                "The window did not open.\nGraphics card: Intel(R) HD Graphics 3000 (8086:0116), driver 9.17.10.4459 of 2016-05-19\n\
                 Graphics card: Spare, driver unknown, problem code 31\nOpenGL: wglCreateContext failed, Windows error 2000\n\
                 eframe: Found no glutin configs. Error: not found\nDirect3D: libEGL.dll not loaded, Windows error 5"
            );
            let (buttons, default) = buttons(&s, &shown);
            assert_eq!((buttons.len(), default), (4, 0));
            let (Press::Open(site), Press::Open(form), Press::Copy(text, _), Press::Close) = (&buttons[0].1, &buttons[1].1, &buttons[2].1, &buttons[3].1) else { panic!("other buttons") };
            assert!(site.contains("intel.com"));
            assert!(form.contains("&what=The%20window%20did%20not%20open.%0AGraphics%20card") && form.len() < 2000, "{form}");
            assert!(text.contains("9.17.10.4459") && text.contains("Windows error 2000") && text.contains(env!("CARGO_PKG_VERSION")));
            // An error too long for an address leaves the form without it: the copied text has it.
            let long = report(&Seen { error: "x".repeat(3000), ..seen(vec![], OpenGl::Fails("GetDC", 0)) });
            assert!(!super::form(&long).contains("&what="));
        }

        /// This computer, whatever it is: Windows answers, and the message is made without a fault.
        #[test]
        fn of_this_computer() {
            let s = Seen { cards: graphics::adapters(), remote: graphics::remote(), gl: graphics::opengl(), error: String::new(), direct3d: String::new() };
            println!("{}\n\n{}", words(&s), report(&s));
            if let OpenGl::Is(version, card) = &s.gl {
                assert!(!version.is_empty() && !card.is_empty());
            }
        }
    }
}
