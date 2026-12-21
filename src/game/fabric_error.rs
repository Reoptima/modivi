//! Fabric's final explanation is about the mods at launch. Never infer those versions from today's files.

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Cause {
    pub owner: String,
    pub owner_id: String,
    pub target: String,
    pub target_id: String,
    pub constraint: String,
    pub found: Option<String>,
    pub conflict: bool,
}

fn named(s: &str) -> Option<(&str, &str, &str)> {
    let (name, tail) = s.strip_prefix('\'')?.split_once("' (")?;
    let (id, tail) = tail.split_once(')')?;
    Some((name, id, tail.trim()))
}

fn rule(s: &str) -> Option<String> {
    if s == "any version" { return Some(String::new()); }
    s.split(" or any version between ").enumerate().map(|(i, part)| {
        let range = if i == 0 { part.strip_prefix("any version between ") } else { Some(part) };
        if let Some(range) = range {
            let (a, b) = range.split_once(" and ")?;
            let bound = |s: &str, yes, no| {
                let (v, kind) = s.split_once(' ')?;
                let op = match kind { "(inclusive)" => yes, "(exclusive)" => no, _ => return None };
                Some(format!("{op}{v}"))
            };
            return Some(format!("{} … {}", bound(a, ">=", ">")?, bound(b, "<=", "<")?));
        }
        let v = part.strip_prefix("version ")?;
        let (n, op) = match v.split_once(' ') {
            Some((n, "or later")) => (n, ">="),
            Some((n, "or earlier")) => (n, "<="),
            Some(_) => return None,
            None => (v, ""),
        };
        Some(format!("{op}{n}"))
    }).collect::<Option<Vec<_>>>().map(|v| v.join(" / "))
}

pub(super) fn parse(line: &str) -> Option<Cause> {
    let line = line.trim().strip_prefix("- ")?.strip_prefix("Mod ")?;
    let (name, id, rest) = named(line)?;
    let (version, rest) = rest.split_once(' ')?;
    let (conflict, rest) = if let Some(r) = rest.strip_prefix("is incompatible with ") {
        (true, r)
    } else { (false, rest.strip_prefix("requires ")?) };
    let (wanted, result) = rest.rsplit_once(", ")?;
    let (spec, dep) = wanted.rsplit_once(" of ")?;
    let (target, target_id) = if let Some(m) = dep.strip_prefix("mod ") {
        let (name, id, _) = named(m)?;
        (name, id)
    } else { (dep, dep) };
    let found = if result == "which is missing!" {
        None
    } else {
        let v = result.strip_prefix("yet a conflicting version is present: ")
            .or_else(|| result.strip_prefix("but only the wrong version is present: "))?;
        Some(v.trim_end_matches('!').to_owned())
    };
    Some(Cause {
        owner: format!("{name} {version}"), owner_id: id.into(),
        target: target.into(), target_id: target_id.into(), constraint: rule(spec)?, found, conflict,
    })
}
