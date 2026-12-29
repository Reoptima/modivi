//! What is behind the error a crash report names. When a mod fails to load, Forge and NeoForge put only its outermost
//! error into the report ("An unexpected critical error was encountered"). The rest of the chain, which often names
//! another mod, is in the report's own list of failed mods or only in the game's log. A log counts only if it is
//! proven to be of the same start of the game, and only its errors do: after a warning the game went on.

use std::path::Path;

/// What Java says of a class that failed to start before: the first failure is elsewhere.
const CLASS: &str = "Could not initialize class ";
/// The same since Java 17, with the first line of that failure.
const FIRST: &str = "java.lang.ExceptionInInitializerError: Exception ";
/// The game could not read some mods' files ("due to above errors": above in the log).
const ABOVE: &str = "Failed to load registries due to ";
const REGISTRIES: &str = "Registry loading errors:";
/// Where the errors of a mixin that did not go in are from.
pub(super) const MIXIN: &str = "org.spongepowered.asm.mixin.";
/// The most of one stack trace kept, and the most of them.
const LONG: usize = 64 << 10;
const MANY: usize = 64;

/// An error the report tells without its whole chain.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Told {
    pub id: String,     // the mod whose loading it stopped, "" if not said
    pub error: String,  // "java.lang.IllegalStateException: Already building", or the loader's own words
    pub behind: String, // the errors behind it, each with its stack; "" if not known
    pub loader: bool,   // from the mod loader's list of what failed
}

impl Told {
    /// Whose fault it is cannot be told from it: a mixin of some mod failed, or a class that had failed before.
    pub fn vague(&self) -> bool {
        self.error.contains(CLASS) || self.error.contains(MIXIN) || errors(&self.behind).any(|l| l.contains(MIXIN))
    }
}

/// The lines that name errors in a stack trace, without the stack: "Caused by: java.lang.IllegalStateException: …".
pub(super) fn errors(trace: &str) -> impl Iterator<Item = &str> {
    trace.lines().filter(|l| !l.is_empty() && !l.starts_with(['\t', ' ']))
}

/// "java.lang.IllegalStateException: Already building" is one, "Create (create) has failed to load" is not.
fn is_error(s: &str) -> bool {
    let class = s.split([':', ' ']).next().unwrap_or("");
    let last = class.rsplit_once('.').map_or("", |(_, l)| l);
    last.starts_with(|c: char| c.is_ascii_uppercase()) && class.chars().all(|c| c.is_ascii_alphanumeric() || "._$".contains(c))
}

/// A line without the game's colours ("§7"), a comment's slashes and the word for no message.
fn plain(line: &str) -> String {
    let mut parts = line.trim_start_matches('/').split('§');
    let mut out = parts.next().unwrap_or("").to_string();
    parts.for_each(|p| out.extend(p.chars().skip(1)));
    out.trim().trim_end_matches(": null").to_string()
}

/// The errors a report tells without their whole chain; none when the report has it all.
pub(super) fn told(report: &str) -> Vec<Told> {
    let (head, rest) = report.split_once("A detailed walkthrough").unwrap_or((report, ""));
    let mut out = sections(rest);
    if out.is_empty() {
        out = listed(head);
    }
    if out.is_empty() {
        out.extend(cut(head));
    }
    out
}

/// The loader's report of a start that failed ("…-fml.txt") has a section for each failure: "-- MOD create --" (Forge,
/// NeoForge up to 1.20.4) or "-- Mod loading issue for: create --", with the chain in lines "Caused by 0: …" and the
/// deepest error in "Exception message: …", its stack after "Stacktrace:".
fn sections(text: &str) -> Vec<Told> {
    let mut out: Vec<Told> = Vec::new();
    let (mut open, mut said) = (false, false);
    for l in text.lines() {
        if let Some(h) = l.strip_prefix("-- ").and_then(|h| h.strip_suffix(" --")) {
            let id = h.strip_prefix("MOD ").or_else(|| h.strip_prefix("Mod loading issue for: "));
            open = id.is_some() || h == "NO MOD INFO AVAILABLE" || h == "Mod loading issue";
            if open {
                out.push(Told { id: id.unwrap_or("").to_string(), loader: true, ..Default::default() });
            }
            continue;
        }
        let Some(x) = out.last_mut().filter(|_| open) else { continue };
        let t = l.trim();
        if let Some(words) = t.strip_prefix("Failure message: ") {
            x.error = words.to_string();
            said = true; // the error itself may follow on the next line
            continue;
        }
        if said && is_error(t) {
            x.error = plain(t);
        }
        said = false;
        let cause = t.strip_prefix("Caused by ").and_then(|c| c.split_once(": ")).map(|(_, e)| e);
        if let Some(e) = cause.or_else(|| t.strip_prefix("Exception message: ")).filter(|e| is_error(e)) {
            x.behind.push_str(&format!("Caused by: {e}\n"));
        } else if t.starts_with("at ") && x.behind.len() < LONG {
            x.behind.push_str(&format!("\t{t}\n"));
        }
    }
    out
}

/// The loader's list of failures in the error of a report ("Loading errors encountered:"), and the one Forge writes over
/// a crash that came after such a failure and only because of it.
fn listed(head: &str) -> Vec<Told> {
    let mut out: Vec<Told> = Vec::new();
    let mut open = false;
    for l in head.lines() {
        if l.contains("Loading errors encountered:") || l.contains("errors that actually stopped mod loading") {
            open = true;
            continue;
        }
        let line = plain(l.trim_end_matches(',')); // Forge joins its list with commas
        open = open && !line.is_empty() && line != "]" && !line.starts_with("at ");
        if !open {
            continue;
        }
        let item = line.strip_prefix("- ");
        let words = item.unwrap_or(&line);
        let id = super::named_ids(words).last().copied().unwrap_or("");
        if item.is_none() && is_error(words) {
            match out.last_mut().filter(|x| !is_error(&x.error)) {
                Some(x) => x.error = words.to_string(),
                None => out.push(Told { error: words.to_string(), loader: true, ..Default::default() }),
            }
        } else if item.is_some() || !id.is_empty() {
            out.push(Told { id: id.to_string(), error: words.to_string(), loader: true, ..Default::default() });
        }
    }
    out
}

/// The last error of the report's chain, when its own words say that the real one was earlier.
fn cut(head: &str) -> Option<Told> {
    let first = head.lines().skip_while(|l| !l.starts_with("Description:")).skip(1).find(|l| !l.trim().is_empty())?;
    let last = head.lines().filter_map(|l| l.strip_prefix("Caused by: ")).next_back().unwrap_or(first).trim();
    let error = match last.strip_prefix(FIRST) {
        Some(e) => e.split(" [in thread ").next().unwrap_or(e).to_string(),
        None if last.contains(CLASS) || last.contains(ABOVE) => last.to_string(),
        None => return None,
    };
    Some(Told { error, ..Default::default() })
}

/// What a report asks of the logs.
pub(super) struct Ask {
    pub crash: usize, // which crash of the list it is
    file: String,     // the report's name: the game logs where it saved it
    uuid: String,     // Forge and NeoForge give a report a number and log it
    pub told: Vec<Told>,
}

impl Ask {
    /// None when the report tells everything itself.
    pub fn new(crash: usize, path: &Path, report: &str, told: Vec<Told>) -> Option<Ask> {
        let uuid = report.lines().find_map(|l| l.trim().strip_prefix("Crash Report UUID: ")).unwrap_or("").trim().to_string();
        let file = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        told.iter().any(|t| t.behind.is_empty()).then_some(Ask { crash, file, uuid, told })
    }
}

/// An error in a log, with its stack.
#[derive(Clone, Debug)]
struct Trace {
    at: i64, // seconds since the log's first line
    head: String,
    text: String,
}

/// What a log has for the reports that asked.
#[derive(Default)]
pub(super) struct Heard {
    traces: Vec<Trace>,
    marks: Vec<(usize, i64)>, // the log names this report (its place among the asking ones), and when
    last: i64,                // its last line, in seconds since the first
}

/// Listens to a log line by line for what the reports ask.
pub(super) struct Ear<'a> {
    asks: &'a [Ask],
    open: Option<Trace>,
    heard: Heard,
}

impl<'a> Ear<'a> {
    pub fn new(asks: &'a [Ask]) -> Self {
        Ear { asks, open: None, heard: Heard::default() }
    }

    /// `at`: when, in seconds since the log's first line; None: the line goes on from the one before.
    pub fn hear(&mut self, line: &str, at: Option<i64>) {
        if self.asks.is_empty() {
            return;
        }
        let Some(at) = at else {
            if let Some(t) = self.open.as_mut().filter(|t| t.text.len() < LONG) {
                t.text.push_str(line);
                t.text.push('\n');
            }
            return;
        };
        self.close();
        self.heard.last = at;
        if line.contains("rash report") {
            let of = |a: &Ask| (!a.uuid.is_empty() && line.contains(&a.uuid)) || (!a.file.is_empty() && line.contains(&a.file));
            self.heard.marks.extend(self.asks.iter().enumerate().filter(|(_, a)| of(a)).map(|(k, _)| (k, at)));
        }
        // "[19:06:20] [Render thread/ERROR]: …"
        let level = line.split('[').nth(2).and_then(|s| s.split(']').next()).unwrap_or("");
        if level.ends_with("/ERROR") || level.ends_with("/FATAL") {
            self.open = Some(Trace { at, head: line.to_string(), text: String::new() });
        }
    }

    /// The trace is over: kept if it has something behind an error that a report tells.
    fn close(&mut self) {
        let Some(t) = self.open.take() else { return };
        if self.asks.iter().flat_map(|a| &a.told).any(|x| x.behind.is_empty() && behind(&t, &x.error).is_some()) {
            if self.heard.traces.len() == MANY {
                self.heard.traces.remove(0);
            }
            self.heard.traces.push(t);
        }
    }

    pub fn done(mut self) -> Heard {
        self.close();
        self.heard
    }
}

/// The errors behind `error` in this trace, if it is there.
fn behind<'t>(t: &'t Trace, error: &str) -> Option<&'t str> {
    if error.contains(ABOVE) {
        return t.head.contains(REGISTRIES).then_some(t.text.as_str());
    }
    if let Some((_, class)) = error.split_once(CLASS) {
        // The trace where this class was starting: the error it stopped with.
        let at = t.text.find(&format!("{}.<clinit>(", class.trim()))?;
        let from = t.text[..at].rfind("\nCaused by: ").map_or(0, |i| i + 1);
        return Some(&t.text[from..]).filter(|s| !s.contains(FIRST));
    }
    let mut lines = t.text.split_inclusive('\n').scan(0, |end, l| {
        *end += l.len();
        Some((*end, l))
    });
    let (end, _) = lines.find(|(_, l)| {
        let l = l.trim_end();
        l.strip_prefix("Caused by: ").unwrap_or(l).trim_end_matches(": null") == error
    })?;
    let from = end + t.text[end..].split_inclusive('\n').take_while(|l| !l.starts_with("Caused by: ")).map(str::len).sum::<usize>();
    (from < t.text.len()).then(|| &t.text[from..])
}

impl Heard {
    /// What the report tells, with what is behind it by this log; None when the log is of another start or has nothing
    /// to add. `k`: the report's place among the asking ones; `since`: its time, in seconds since the log's first line.
    pub fn answer(&self, k: usize, ask: &Ask, since: i64) -> Option<Vec<Told>> {
        // The log names the report, or the report was written while this game ran. One with a number must be named.
        let by_time = || (ask.uuid.is_empty() && (0..=self.last + 60).contains(&since)).then_some(since + 5);
        let until = self.marks.iter().find(|m| m.0 == k).map(|m| m.1).or_else(by_time)?;
        let mut told = ask.told.clone();
        for t in told.iter_mut().filter(|t| t.behind.is_empty()) {
            t.behind = self.find(t, until).unwrap_or("").to_string();
        }
        (told != ask.told).then_some(told)
    }

    fn find(&self, told: &Told, until: i64) -> Option<&str> {
        let fits: Vec<(&Trace, &str)> = self.traces.iter().filter(|t| t.at <= until).filter_map(|t| Some((t, behind(t, &told.error)?))).collect();
        if told.error.contains(ABOVE) {
            return fits.last().map(|f| f.1);
        }
        // Several errors can start with the same words. The one logged for this mod counts; else all must have one root.
        let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
        let own: Vec<&str> = fits.iter().filter(|(t, _)| t.head.split(|c| !word(c)).any(|w| w == told.id)).map(|f| f.1).collect();
        let all = if own.is_empty() || told.id.is_empty() { fits.iter().map(|f| f.1).collect() } else { own };
        let root = |s: &str| errors(s).last().map(|l| l.trim_start_matches("Caused by: ").to_string());
        let first = *all.first()?;
        all.iter().all(|s| root(s) == root(first)).then_some(first)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{T0, jar, put};
    use super::super::*;
    use super::*;

    const UUID: &str = "11111111-2222-3333-4444-555555555555";

    /// A game on 2026-11-18 (`T0` is 11:06:40 UTC, as are the logs), with a mod whose code was running, one with a broken
    /// mixin, and others whose mixins are only on the loader's way.
    fn game(name: &str) -> (PathBuf, Report) {
        let root = crate::testkit::temp(name);
        let mut items: Vec<Item> = [("Accessories", "accessories"), ("Bees", "the_bees"), ("Iris", "iris"), ("Moonlight", "moonlight"), ("Sodium", "sodium")]
            .iter()
            .map(|(file, id)| jar(file, id, &[&format!("com.example.{id}")]))
            .collect();
        for it in &mut items {
            it.path = root.join(&it.path);
            it.local.mixins = vec![format!("{}.mixins.json", it.local.id)];
        }
        (root, Report { items, ..Default::default() })
    }

    /// NeoForge's own words (from a player's report and log), with made-up mods, times and numbers.
    fn neoforge(uuid: &str) -> String {
        format!(
            "---- Minecraft Crash Report ----
// Uh... Did I do that?

Time: 2026-11-18 11:07:00
Description: Initializing game

net.neoforged.fml.ModLoadingException: Loading errors encountered:
\t- Bees (the_bees) encountered an error while dispatching the net.neoforged.neoforge.client.event.EntityRenderersEvent$RegisterRenderers event
\t  org.spongepowered.asm.mixin.transformer.throwables.MixinTransformerError: An unexpected critical error was encountered

\tat MC-BOOTSTRAP/fml_loader@4.0.24/net.neoforged.fml.ModContainer.acceptEvent(ModContainer.java:181) ~[loader-4.0.24.jar:4.0] {{}}
\tat TRANSFORMER/neoforge@21.1.66/net.neoforged.neoforge.client.ClientHooks.initClientHooks(ClientHooks.java:1027) ~[neoforge.jar:?] {{re:mixin,pl:mixin:APP:accessories.mixins.json:HooksMixin from mod accessories,pl:mixin:APP:moonlight.mixins.json:HooksMixin from mod moonlight,pl:mixin:APP:sodium.mixins.json:HooksMixin from mod sodium,pl:mixin:A}}


A detailed walkthrough of the error, its code path and all known details is as follows:
---------------------------------------------------------------------------------------

-- System Details --
Details:
\tMinecraft Version: 1.21.1
\tCrash Report UUID: {uuid}
"
        )
    }

    fn log(level: &str, uuid: &str) -> String {
        let trace = "org.spongepowered.asm.mixin.transformer.throwables.MixinTransformerError: An unexpected critical error was encountered
\tat MC-BOOTSTRAP/org.spongepowered.mixin/org.spongepowered.asm.mixin.transformer.MixinProcessor.applyMixins(MixinProcessor.java:392) ~[sponge-mixin.jar:?]
\tat TRANSFORMER/minecraft@1.21.1/net.minecraft.client.renderer.entity.EntityRenderers.<clinit>(EntityRenderers.java:32) ~[client.jar:?]
\tat TRANSFORMER/the_bees@7.7/com.example.the_bees.client.BeesClient.registerEntityRenderers(BeesClient.java:43) ~[bees.jar:?]
Caused by: org.spongepowered.asm.mixin.injection.throwables.InjectionError: Critical injection failure: Callback method changeId(Lnet/minecraft/A;)V in iris.mixins.json:MixinHumanoidArmorLayer from mod iris failed injection check, (0/1) succeeded. Scanned 0 target(s). No refMap loaded.
\tat MC-BOOTSTRAP/org.spongepowered.mixin/org.spongepowered.asm.mixin.injection.struct.InjectionInfo.postInject(InjectionInfo.java:468) ~[sponge-mixin.jar:?]
\t... 45 more";
        format!(
            "[18Nov2026 11:06:40.100] [main/INFO] [cpw.mods.modlauncher.Launcher/MODLAUNCHER]: ModLauncher running
[18Nov2026 11:06:59.339] [Render thread/{level}] [net.neoforged.fml.javafmlmod.FMLModContainer/]: Exception caught during firing event: An unexpected critical error was encountered
\tIndex: 0
\tListeners:
\t\t0: com.example.the_bees.neoforge.Events$$Lambda/0x0000000801e214e8@26bf11d7
{trace}
[18Nov2026 11:06:59.341] [Render thread/{level}] [net.neoforged.fml.ModContainer/LOADING]: Caught exception during event net.neoforged.neoforge.client.event.EntityRenderersEvent$RegisterRenderers@1b5a6a1c dispatch for modid the_bees
{trace}
[18Nov2026 11:07:00.676] [Render thread/FATAL] [net.neoforged.neoforge.common.NeoForgeMod/]: Preparing crash report with UUID {uuid}
"
        )
    }

    fn who(c: &Crash) -> Vec<(&str, Why)> {
        c.suspects.iter().map(|s| (s.name.as_str(), s.why)).collect()
    }

    fn look(root: &Path, r: &Report, report: &str, log: &str) -> Vec<Group> {
        put(&root.join("crash-reports/crash-2026-11-18_11.07.00-client.txt"), report.as_bytes(), T0 + 20);
        put(&root.join("logs/latest.log"), log.as_bytes(), T0 + 21);
        analyse(root, r, &[])
    }

    /// The report names the mod that was loading and an error without a cause; the log of the same start tells that
    /// another mod's mixin broke. That one is named, and the first thing to try is another version of it.
    #[test]
    fn the_cause_is_only_in_the_log() {
        let (root, r) = game("crash-cause-log");
        let g = look(&root, &r, &neoforge(UUID), &log("ERROR", UUID));
        let c = g[0].newest();
        assert_eq!(who(c), [("Iris", Why::Named), ("Bees", Why::Code)]);
        assert!(c.details.iter().any(|l| l.contains("from mod iris failed injection check")), "{:?}", c.details);
        let tips = advice(&g[0]);
        assert_eq!((tips[0].text.clone(), tips[0].help.clone()), (t!("crash-mixin", name = "Iris"), Some(Help::Versions(r.items[2].path.clone()))));
        assert_eq!(tips[1].text, t!("crash-suspect-off", name = "Iris"));
        assert_eq!(tips.len(), 2);
        let key = c.key.clone();
        // The mod taken out since is still the one named.
        let left = Report { items: r.items.iter().filter(|it| it.local.id != "iris").cloned().collect(), ..Default::default() };
        let known = neoforge(UUID).replace("\tCrash Report", "\tMod List: \n\t\tiris.jar |Iris |iris |1.8.0 |Manifest: NOSIGNATURE\n\tCrash Report");
        let g = look(&root, &left, &known, &log("ERROR", UUID));
        assert_eq!(who(g[0].newest()), [("Iris", Why::Named), ("Bees", Why::Code)]);
        assert!(advice(&g[0]).iter().any(|t| t.text == t!("crash-suspect-gone", name = "Iris")));

        // A log of another start, one that names no report, and a mixin that was only warned about: nothing is taken.
        let other = log("ERROR", "99999999-2222-3333-4444-555555555555");
        let silent = other.lines().filter(|l| !l.contains("Preparing")).collect::<Vec<_>>().join("\n");
        // What went wrong after the report was written is not its cause either.
        let first = log("ERROR", UUID);
        let (before, after) = first.split_once("[18Nov2026 11:06:59.339]").unwrap();
        let (traces, mark) = after.split_once("[18Nov2026 11:07:00.676]").unwrap();
        let late = format!("{before}[18Nov2026 11:07:00.676]{mark}[18Nov2026 11:07:09.339]{}", traces.replace("11:06:59.341", "11:07:09.341"));
        for (what, log) in [("another start", other), ("not proven", silent), ("a warning", log("WARN", UUID)), ("later", late)] {
            let g = look(&root, &r, &neoforge(UUID), &log);
            let c = g[0].newest();
            assert_eq!(who(c), [("Bees", Why::Code), ("Accessories", Why::Mixin), ("Moonlight", Why::Mixin), ("Sodium", Why::Mixin)], "{what}");
            // The card stays the same one when the log is gone; nobody is called guilty.
            assert_eq!(c.key, key, "{what}");
            assert_eq!(advice(&g[0]).iter().map(|t| t.text.clone()).collect::<Vec<_>>(), [t!("crash-suspect-several", name = "Bees")], "{what}");
        }
        let _ = fs::remove_dir_all(&root);
    }

    /// A report without a number (Fabric): its start is told by the time, and the log is packed by then. Java remembers
    /// only that the class had failed to start.
    #[test]
    fn a_class_that_failed_before() {
        let (root, r) = game("crash-cause-class");
        let report = "---- Minecraft Crash Report ----
Time: 2026-11-18 11:07:00
Description: Rendering entity in world

java.lang.NoClassDefFoundError: Could not initialize class net.minecraft.class_897
\tat knot//net.minecraft.class_898.method_3954(class_898.java:140)

A detailed walkthrough of the error, its code path and all known details is as follows:
";
        let trace = "[11:06:50] [Render thread/ERROR]: Could not add the model
java.lang.ExceptionInInitializerError
\tat knot//com.example.the_bees.Models.add(Models.java:3)
Caused by: java.lang.RuntimeException: Mixin transformation of net.minecraft.class_5000 failed
\tat knot//net.minecraft.class_897.<clinit>(class_897.java:20)
\t... 6 more
Caused by: org.spongepowered.asm.mixin.throwables.MixinApplyError: Mixin [moonlight.mixins.json:ModelMixin from mod moonlight] from phase [DEFAULT] in config [moonlight.mixins.json] FAILED during APPLY
\t... 7 more
";
        let log = |from: &str| format!("[{from}] [main/INFO]: Loading Minecraft 1.21.1\n{trace}[11:07:00] [Render thread/ERROR]: Unreported exception thrown!\n");
        let pack = |text: &str| {
            let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
            std::io::Write::write_all(&mut gz, text.as_bytes()).unwrap();
            put(&root.join("logs/2026-11-18-1.log.gz"), &gz.finish().unwrap(), T0 + 21);
        };
        put(&root.join("crash-reports/crash-2026-11-18_11.07.00-client.txt"), report.as_bytes(), T0 + 20);
        put(&root.join("logs/latest.log"), b"[11:20:00] [main/INFO]: Loading Minecraft 1.21.1\n[11:20:09] [Render thread/INFO]: x\n", T0 + 809);
        pack(&log("11:06:40"));
        let g = analyse(&root, &r, &[]);
        assert_eq!(who(g[0].newest()), [("Moonlight", Why::Named)]);
        // Java 17 and newer keep the first line of what had failed.
        let newer = report.replace("\n\nA detailed", "\nCaused by: java.lang.ExceptionInInitializerError: Exception java.lang.RuntimeException: Mixin transformation of net.minecraft.class_5000 failed [in thread \"Render thread\"]\n\tat knot//net.minecraft.class_897.<clinit>(class_897.java:20)\n\nA detailed");
        put(&root.join("crash-reports/crash-2026-11-18_11.07.00-client.txt"), newer.as_bytes(), T0 + 20);
        assert_eq!(who(analyse(&root, &r, &[])[0].newest()), [("Moonlight", Why::Named)]);
        // The same words in a game of an hour before.
        pack(&log("10:06:40").replace("[11:0", "[10:0"));
        assert!(analyse(&root, &r, &[])[0].newest().suspects.is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    /// The loader's own report of a start that failed tells everything, but below its head. A mixin of Forge is told by its
    /// file alone, which the mod names only in its manifest: the mod is the one that has the file.
    #[test]
    fn a_report_of_mods_that_would_not_load() {
        let (root, mut r) = game("crash-cause-fml");
        r.items[3].local.mixins.clear();
        crate::testkit::zip(&r.items[3].path, &[("moonlight.mixins.json", "{}")]);
        let forge = "---- Minecraft Crash Report ----
Time: 2026-11-18 11:07:00
Description: Mod loading error has occurred

java.lang.Exception: Mod Loading has failed
\tat net.minecraftforge.logging.CrashReportExtender.dumpModLoadingCrashReport(CrashReportExtender.java:85) ~[forge.jar%23160!/:?] {re:classloading}


A detailed walkthrough of the error, its code path and all known details is as follows:
---------------------------------------------------------------------------------------

-- Head --
Thread: Render thread
-- MOD the_bees --
Details:
\tCaused by 0: java.lang.reflect.InvocationTargetException
\t\tat jdk.internal.reflect.NativeConstructorAccessorImpl.newInstance0(Native Method) ~[?:?] {}

\tCaused by 1: org.spongepowered.asm.mixin.transformer.throwables.MixinTransformerError: An unexpected critical error was encountered
\t\tat org.spongepowered.asm.mixin.transformer.MixinProcessor.applyMixins(MixinProcessor.java:392) ~[mixin-0.8.5.jar:0.8.5] {}

\tMod File: /C:/Games/mods/bees.jar
\tFailure message: Bees (the_bees) has failed to load correctly
\t\tjava.lang.reflect.InvocationTargetException: null
\tMod Version: 1.0
\tMod Issue URL: https://github.com/example/bees/issues
\tException message: org.spongepowered.asm.mixin.injection.throwables.InjectionError: Critical injection failure: Callback method moonlight$x()V in moonlight.mixins.json:HiveMixin failed injection check, (0/1) succeeded. Scanned 1 target(s). Using refmap moonlight.refmap.json
Stacktrace:
\tat org.spongepowered.asm.mixin.injection.struct.InjectionInfo.postInject(InjectionInfo.java:468) ~[mixin-0.8.5.jar:0.8.5] {}


-- System Details --
Details:
\tCrash Report UUID: 11111111-2222-3333-4444-555555555555
";
        let g = look(&root, &r, forge, "");
        assert_eq!(who(g[0].newest()), [("Moonlight", Why::Named), ("Bees", Why::Code)]);
        assert_eq!(advice(&g[0])[0].text, t!("crash-mixin", name = "Moonlight"));
        let key = g[0].newest().key.clone();

        // NeoForge's form, and a mod that broke by itself: the loader names it.
        let own = "---- Minecraft Crash Report ----
Time: 2026-11-18 11:07:00
Description: Mod loading failures have occurred; consult the issue messages for more details

net.neoforged.neoforge.logging.CrashReportExtender$ModLoadingCrashException: Mod loading has failed


A detailed walkthrough of the error, its code path and all known details is as follows:
---------------------------------------------------------------------------------------

-- Mod loading issue for: accessories --
Details:
\tMod file: /C:/Games/mods/accessories.jar
\tFailure message: Accessories (accessories) has failed to load correctly
\t\tjava.lang.IllegalStateException: No slots
\tMod version: 1.0
\tMod issues URL: <No issues URL found>
\tException message: java.lang.IllegalStateException: No slots
Stacktrace:
\tat TRANSFORMER/moonlight@1.0/com.example.moonlight.Slots.of(Slots.java:7) ~[moonlight.jar%23181!/:?] {re:classloading}
\tat TRANSFORMER/accessories@1.0/com.example.accessories.Accessories.<init>(Accessories.java:36) ~[accessories.jar%23341!/:?] {re:classloading}
";
        let g = look(&root, &r, own, "");
        assert_eq!(who(g[0].newest()), [("Accessories", Why::Named), ("Moonlight", Why::Code)]);
        assert_ne!(g[0].newest().key, key, "another mod's failure is another card");
        let tips: Vec<String> = advice(&g[0]).into_iter().map(|t| t.text).collect();
        assert_eq!(tips, [t!("crash-loading", name = "Accessories"), t!("crash-suspect-off", name = "Accessories")]);

        // A part of the loader that is not there is no missing mod.
        let old = own.replace("java.lang.IllegalStateException: No slots", "java.lang.NoClassDefFoundError: net/neoforged/fml/Bindings");
        let g = look(&root, &r, &old, "");
        assert_eq!(advice(&g[0])[0].text, t!("crash-missing-in-mod", who = "named", name = "Accessories", owner = "NeoForge"));
        let _ = fs::remove_dir_all(&root);
    }

    /// The files of mods the game could not read: the report says only that the errors are above.
    #[test]
    fn mods_files_the_game_could_not_read() {
        let (root, r) = game("crash-cause-files");
        let report = "---- Minecraft Crash Report ----
Time: 2026-11-18 11:07:00
Description: mouseClicked event handler

java.util.concurrent.CompletionException: java.lang.IllegalStateException: Failed to load registries due to above errors
\tat java.util.concurrent.CompletableFuture.reportJoin(CompletableFuture.java:413) ~[?:?]
Caused by: java.lang.IllegalStateException: Failed to load registries due to above errors
\tat net.minecraft.resources.RegistryDataLoader.load(RegistryDataLoader.java:77) ~[client.jar:?]
\t... 44 more

A detailed walkthrough of the error, its code path and all known details is as follows:
";
        let log = "[11:06:40] [main/INFO]: Loading Minecraft 1.20.1
[11:06:59] [Render thread/ERROR]: Registry loading errors:
> Errors in registry minecraft:worldgen/biome:
>> Errors in element accessories:hive:
java.lang.IllegalStateException: Failed to parse accessories:worldgen/biome/hive.json from pack mod/the_bees
\tat net.minecraft.resources.RegistryDataLoader.loadContents(RegistryDataLoader.java:147)
Caused by: java.lang.IllegalStateException: Unknown registry key
\t... 8 more
[11:07:00] [Render thread/ERROR]: Unreported exception thrown!
";
        let g = look(&root, &r, report, log);
        assert_eq!(who(g[0].newest()), [("Bees", Why::Owner), ("Accessories", Why::Owner)]);
        let _ = fs::remove_dir_all(&root);
    }

    /// The other forms of the loader's list: Forge and NeoForge up to 1.20.4, and Forge's note over a later crash.
    #[test]
    fn lists_of_what_failed() {
        let list = |text: &str| told(text).into_iter().map(|t| (t.id, t.error)).collect::<Vec<_>>();
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        let old = "Description: Initializing game

net.minecraftforge.fml.LoadingFailedException: Loading errors encountered: [
\tSeasons (beta) (seasons) has failed to load correctly
§7java.lang.reflect.InvocationTargetException: null,
\tAn uncaught parallel processing error has occurred.
§7java.lang.IllegalStateException: No slots
]
\tat net.minecraftforge.fml.ModLoader.waitForTransition(ModLoader.java:246) ~[fmlcore.jar:?]
";
        let want = [pair("seasons", "java.lang.reflect.InvocationTargetException"), pair("", "java.lang.IllegalStateException: No slots")];
        assert_eq!(list(old), want);
        let note = "// Mod loading had already failed before this crash happened, so this crash is most likely a side effect of that failure.
// These are the errors that actually stopped mod loading (full report: C:\\Games\\crash-reports\\a-fml.txt):
//   - Seasons (seasons) has failed to load correctly
//     java.lang.IllegalStateException: No slots

Description: Rendering overlay

java.lang.NullPointerException: x
";
        assert_eq!(list(note), [pair("seasons", "java.lang.IllegalStateException: No slots")]);
        // A report with its whole chain asks the logs nothing.
        let whole = "Description: Initializing game

java.lang.RuntimeException: Could not execute entrypoint stage 'client' due to errors, provided by 'the_bees' at 'x.Y'!
Caused by: org.spongepowered.asm.mixin.transformer.throwables.MixinTransformerError: An unexpected critical error was encountered
Caused by: org.spongepowered.asm.mixin.injection.throwables.InjectionError: Critical injection failure
";
        assert!(told(whole).is_empty());
    }
}
