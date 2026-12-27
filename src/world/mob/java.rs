//! A small reader and runner of Java classes: the game keeps its mobs' shapes as code, not as files, so that code is run
//! (`shapes.rs`). Only what such code needs is here — numbers, strings, objects, lists, calls — and nothing reaches outside:
//! no files, no network, no threads. A class file may be broken or made to harm: there is a limit on steps, time, depth and
//! memory, and no chain of classes or objects is followed without an end. What is not known comes out as `V::Unknown`, and
//! the rest goes on: one odd mob does not take the others away.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// A constant of a class file.
#[derive(Clone, Debug)]
enum Const {
    Text(Rc<str>),
    Int(i32),
    Float(f32),
    Long(i64),
    Double(f64),
    Class(u16),
    Str(u16),
    Member(u16, u16), // of which class, its name and type
    Named(u16, u16),
    Handle(u8, u16),
    Dynamic(u16, u16),
    Other,
}

struct Method {
    name: Rc<str>,
    desc: Rc<str>,
    is_static: bool,
    code: Vec<u8>,
    locals: usize,
}

struct Class {
    name: Rc<str>,
    parent: Option<Rc<str>>,
    interfaces: Vec<Rc<str>>,
    pool: Vec<Const>,
    fields: Vec<(Rc<str>, Rc<str>, bool)>, // its own: name, type, static
    methods: Vec<Method>,
    boot: Vec<(u16, Vec<u16>)>,
}

/// Reads numbers off a class file.
struct Bytes<'a>(&'a [u8], usize);

impl Bytes<'_> {
    fn u1(&mut self) -> Option<u8> {
        let b = *self.0.get(self.1)?;
        self.1 += 1;
        Some(b)
    }

    fn u2(&mut self) -> Option<u16> {
        Some((self.u1()? as u16) << 8 | self.u1()? as u16)
    }

    fn u4(&mut self) -> Option<u32> {
        Some((self.u2()? as u32) << 16 | self.u2()? as u32)
    }

    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let b = self.0.get(self.1..self.1.checked_add(n)?)?;
        self.1 += n;
        Some(b)
    }
}

impl Class {
    fn parse(data: &[u8]) -> Option<Class> {
        let mut r = Bytes(data, 0);
        if data.len() > CLASS || r.u4()? != 0xCAFE_BABE {
            return None;
        }
        r.u4()?;
        let n = r.u2()? as usize;
        let mut pool = vec![Const::Other];
        while pool.len() < n {
            let c = match r.u1()? {
                1 => {
                    let len = r.u2()? as usize;
                    Const::Text(String::from_utf8_lossy(r.take(len)?).into())
                }
                3 => Const::Int(r.u4()? as i32),
                4 => Const::Float(f32::from_bits(r.u4()?)),
                5 => Const::Long(((r.u4()? as u64) << 32 | r.u4()? as u64) as i64),
                6 => Const::Double(f64::from_bits((r.u4()? as u64) << 32 | r.u4()? as u64)),
                7 => Const::Class(r.u2()?),
                8 => Const::Str(r.u2()?),
                9..=11 => Const::Member(r.u2()?, r.u2()?),
                12 => Const::Named(r.u2()?, r.u2()?),
                15 => Const::Handle(r.u1()?, r.u2()?),
                17 | 18 => Const::Dynamic(r.u2()?, r.u2()?),
                16 | 19 | 20 => {
                    r.u2()?;
                    Const::Other
                }
                _ => return None,
            };
            let wide = matches!(c, Const::Long(_) | Const::Double(_));
            pool.push(c);
            if wide {
                pool.push(Const::Other);
            }
        }
        let text = |k: u16| match pool.get(k as usize) {
            Some(Const::Text(t)) => Some(t.clone()),
            _ => None,
        };
        let class = |k: u16| match pool.get(k as usize) {
            Some(Const::Class(n)) => text(*n),
            _ => None,
        };
        r.u2()?;
        let name = class(r.u2()?)?;
        let parent = class(r.u2()?);
        let mut interfaces = Vec::new();
        for _ in 0..r.u2()? {
            interfaces.extend(class(r.u2()?));
        }
        let mut fields = Vec::new();
        for _ in 0..r.u2()? {
            let access = r.u2()?;
            let (name, desc) = (text(r.u2()?)?, text(r.u2()?)?);
            for _ in 0..r.u2()? {
                r.u2()?;
                let len = r.u4()? as usize;
                r.take(len)?;
            }
            fields.push((name, desc, access & 8 != 0));
        }
        let mut methods = Vec::new();
        for _ in 0..r.u2()? {
            let access = r.u2()?;
            let (name, desc) = (text(r.u2()?)?, text(r.u2()?)?);
            let (mut code, mut locals) = (Vec::new(), 0);
            for _ in 0..r.u2()? {
                let kind = text(r.u2()?);
                let len = r.u4()? as usize;
                // Nothing of it is read past its end: many could hold the same bytes else.
                let mut r = Bytes(r.take(len)?, 0);
                if kind.as_deref() == Some("Code") {
                    r.u2()?;
                    locals = r.u2()? as usize;
                    let len = r.u4()? as usize;
                    code = r.take(len)?.to_vec();
                }
            }
            methods.push(Method { name, desc, is_static: access & 8 != 0, code, locals });
        }
        let mut boot = Vec::new();
        for _ in 0..r.u2()? {
            let kind = text(r.u2()?);
            let len = r.u4()? as usize;
            let mut r = Bytes(r.take(len)?, 0);
            if kind.as_deref() == Some("BootstrapMethods") {
                for _ in 0..r.u2()? {
                    let of = r.u2()?;
                    let mut args = Vec::new();
                    for _ in 0..r.u2()? {
                        args.push(r.u2()?);
                    }
                    boot.push((of, args));
                }
            }
        }
        Some(Class { name, parent, interfaces, pool, fields, methods, boot })
    }

    /// A text, or the text of a class or a string (which may name nothing but a text).
    fn text(&self, k: u16) -> Option<Rc<str>> {
        let of = match self.pool.get(k as usize)? {
            Const::Class(n) | Const::Str(n) => self.pool.get(*n as usize)?,
            c => c,
        };
        if let Const::Text(t) = of { Some(t.clone()) } else { None }
    }

    /// A member named in the pool: its class, name and type.
    fn member(&self, k: u16) -> Option<Member> {
        let (of, named) = match self.pool.get(k as usize)? {
            Const::Member(of, named) => (self.text(*of)?, *named),
            Const::Dynamic(_, named) => ("".into(), *named),
            _ => return None,
        };
        let Const::Named(n, d) = self.pool.get(named as usize)? else { return None };
        Some(Member { of, name: self.text(*n)?, desc: self.text(*d)? })
    }
}

#[derive(Clone, Debug)]
pub struct Member {
    of: Rc<str>,
    name: Rc<str>,
    desc: Rc<str>,
}

/// A value.
#[derive(Clone, Debug, Default)]
pub enum V {
    #[default]
    Unknown,
    Null,
    Int(i32), // also a truth, a byte, a letter
    Long(i64),
    Float(f32),
    Double(f64),
    Str(Rc<str>),
    Class(Rc<str>),
    Obj(Rc<Obj>),
}

#[derive(Debug)]
pub struct Obj {
    pub class: Rc<str>,
    pub fields: RefCell<Vec<(Rc<str>, V)>>,
    pub data: RefCell<Data>,
}

pub type Pairs = Vec<(V, V)>;

/// What an object of Java's own classes holds.
#[derive(Debug, Default)]
pub enum Data {
    #[default]
    None,
    List(Vec<V>),
    Map(Pairs),
    Text(String),
    Call(u8, Member, Vec<V>), // a lambda: what it calls, and what it caught
}

impl V {
    pub fn obj(&self) -> Option<&Rc<Obj>> {
        match self {
            V::Obj(o) => Some(o),
            _ => None,
        }
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            V::Str(s) => Some(s),
            _ => None,
        }
    }

    /// A number, whichever kind.
    pub fn number(&self) -> Option<f64> {
        match self {
            V::Int(n) => Some(*n as f64),
            V::Long(n) => Some(*n as f64),
            V::Float(n) => Some(*n as f64),
            V::Double(n) => Some(*n),
            _ => None,
        }
    }

    pub fn list(&self) -> Vec<V> {
        self.obj().map_or(Vec::new(), |o| if let Data::List(l) = &*o.data.borrow() { l.clone() } else { Vec::new() })
    }

    pub fn map(&self) -> Vec<(V, V)> {
        self.obj().map_or(Vec::new(), |o| if let Data::Map(m) = &*o.data.borrow() { m.clone() } else { Vec::new() })
    }

    fn same(&self, o: &V) -> bool {
        self.alike(o, 6, &mut 10_000)
    }

    /// `deep`: how many objects in one another are looked into; `left`: how many values in all.
    fn alike(&self, o: &V, deep: usize, left: &mut usize) -> bool {
        if *left == 0 {
            return false;
        }
        *left -= 1;
        match (self, o) {
            (V::Null, V::Null) => true,
            (V::Int(a), V::Int(b)) => a == b,
            (V::Str(a), V::Str(b)) => a == b,
            (V::Class(a), V::Class(b)) => a == b,
            (V::Obj(a), V::Obj(b)) if Rc::ptr_eq(a, b) => true,
            (V::Obj(a), V::Obj(b)) if deep > 0 && a.class == b.class => {
                let (a, b) = (a.fields.borrow(), b.fields.borrow());
                a.len() == b.len() && !a.is_empty() && a.iter().zip(b.iter()).all(|(x, y)| x.1.alike(&y.1, deep - 1, left))
            }
            _ => false,
        }
    }
}

impl Obj {
    /// What a lambda calls: a copy, its object may be written to while it is called.
    fn call(&self) -> Option<(u8, Member, Vec<V>)> {
        if let Data::Call(kind, to, caught) = &*self.data.borrow() { Some((*kind, to.clone(), caught.clone())) } else { None }
    }

    pub fn field(&self, name: &str) -> Option<V> {
        self.fields.borrow().iter().find(|f| &*f.0 == name).map(|f| f.1.clone())
    }

    fn set(&self, name: &Rc<str>, v: V) {
        let mut fields = self.fields.borrow_mut();
        match fields.iter_mut().find(|f| f.0 == *name) {
            Some(f) => f.1 = v,
            None => fields.push((name.clone(), v)),
        }
    }
}

/// How many values a method takes, by its type, and whether it gives one back.
fn takes(desc: &str) -> (Vec<u8>, u8) {
    let b = desc.as_bytes();
    let mut k = 1;
    let mut out = Vec::new();
    while k < b.len() && b[k] != b')' {
        let first = b[k];
        while b.get(k) == Some(&b'[') {
            k += 1;
        }
        if b.get(k) == Some(&b'L') {
            while k < b.len() && b[k] != b';' {
                k += 1;
            }
        }
        k += 1;
        out.push(if first == b'[' { b'L' } else { first });
    }
    (out, b.get(k + 1).copied().unwrap_or(b'V'))
}

type Load<'a> = dyn FnMut(&str) -> Option<Vec<u8>> + 'a;

/// Runs code of the classes `load` gives.
pub struct Java<'a> {
    load: Box<Load<'a>>,
    classes: HashMap<Rc<str>, Option<Rc<Class>>>,
    statics: HashMap<(Rc<str>, Rc<str>), V>,
    begun: std::collections::HashSet<Rc<str>>,
    steps: u32,
    looked: u32, // how many times it was asked whether time is over
    until: Instant,
    last: Instant,
    held: usize, // bytes of what was made: objects' values, texts, classes
    /// Every object made, till all goes: so that a long chain of them is not let go one within another.
    all: Vec<Rc<Obj>>,
    /// The map builders made, in order: what a method put in one is there even where the rest of it did not run.
    pub built: Vec<Rc<Obj>>,
}

/// Of one run at most: steps, time, calls within calls. Of all runs: time, objects, bytes held (the game's own shapes: 11 MB, 27 thousand objects, 2 million steps).
/// Classes over one another; a method's own values; a text; a class file.
const STEPS: u32 = 20_000_000;
const TIME: Duration = Duration::from_secs(4);
const WHOLE: Duration = Duration::from_secs(8);
const DEPTH: usize = 60;
const OBJECTS: usize = 400_000;
const HELD: usize = 64 << 20;
const FAMILY: usize = 32;
const STACK: usize = 4096;
const TEXT: usize = 1 << 16;
const CLASS: usize = 4 << 20;

/// Bytes of a value.
const VALUE: usize = size_of::<V>();

impl Drop for Java<'_> {
    fn drop(&mut self) {
        self.statics.clear();
        for o in &self.all {
            o.fields.borrow_mut().clear();
            *o.data.borrow_mut() = Data::None;
        }
    }
}

impl<'a> Java<'a> {
    pub fn new(load: impl FnMut(&str) -> Option<Vec<u8>> + 'a) -> Java<'a> {
        Java { load: Box::new(load), classes: HashMap::new(), statics: HashMap::new(), begun: Default::default(), steps: 0, looked: 0, until: Instant::now(), last: Instant::now() + WHOLE, held: 0, all: Vec::new(), built: Vec::new() }
    }

    fn class(&mut self, name: &str) -> Option<Rc<Class>> {
        if let Some(c) = self.classes.get(name) {
            return c.clone();
        }
        // Java's own and the libraries' are not in the game's file.
        let own = ["java/", "com/google/", "org/joml/", "it/unimi/", "org/slf4j/", "com/mojang/serialization/", "com/mojang/datafixers/"].iter().any(|p| name.starts_with(p));
        let c = if own || self.held > HELD { None } else { (self.load)(name).and_then(|d| Some((d.len(), Class::parse(&d)?))) };
        let c = c.map(|(len, c)| {
            self.room(len * 2);
            Rc::new(c)
        });
        self.classes.insert(name.into(), c.clone());
        c
    }

    /// The names of `class`' methods that take nothing and give a value of type `desc`.
    pub fn makers(&mut self, class: &str, desc: &str) -> Vec<String> {
        let Some(c) = self.class(class) else { return Vec::new() };
        c.methods.iter().filter(|m| m.is_static && &*m.desc == desc).map(|m| m.name.to_string()).collect()
    }

    /// Runs a class' static method that takes nothing.
    pub fn run(&mut self, class: &str, name: &str, desc: &str) -> V {
        (self.steps, self.until) = (0, (Instant::now() + TIME).min(self.last));
        self.call_static(class, name, desc, Vec::new(), 0)
    }

    /// A new object of Java's own classes.
    fn made(&mut self, class: &str, data: Data) -> V {
        self.object(Obj { class: class.into(), fields: RefCell::default(), data: RefCell::new(data) })
    }

    fn list(&mut self, items: Vec<V>) -> V {
        self.made("java/util/ArrayList", Data::List(items))
    }

    fn object(&mut self, o: Obj) -> V {
        let values = match &*o.data.borrow() {
            Data::List(l) | Data::Call(_, _, l) => l.len(),
            Data::Map(m) => m.len() * 2,
            Data::None | Data::Text(_) => 0,
        };
        let fields = o.fields.borrow().len();
        self.steps = self.steps.saturating_add(values as u32 / 8);
        if self.all.len() >= OBJECTS || !self.room(size_of::<Obj>() + values * VALUE + fields * size_of::<(Rc<str>, V)>()) {
            return V::Unknown;
        }
        let o = Rc::new(o);
        self.all.push(o.clone());
        V::Obj(o)
    }

    /// Takes note of so many more bytes; false: there is no room for them.
    fn room(&mut self, bytes: usize) -> bool {
        self.held = self.held.saturating_add(bytes);
        self.held <= HELD
    }

    /// A text made.
    fn words(&mut self, s: String) -> V {
        if s.len() > TEXT || !self.room(s.len()) { V::Unknown } else { V::Str(s.into()) }
    }

    /// Whether a run has gone on for too long, or holds too much.
    fn spent(&mut self) -> bool {
        self.steps = self.steps.saturating_add(1);
        self.looked = self.looked.wrapping_add(1);
        if self.looked.is_multiple_of(256) && Instant::now() > self.until {
            self.steps = u32::MAX;
        }
        self.steps > STEPS || self.held > HELD
    }

    /// The place of a value among others; each look is paid for.
    fn find_value<'v>(&mut self, mut all: impl Iterator<Item = &'v V>, v: &V) -> Option<usize> {
        let mut left = 200_000;
        let at = all.position(|x| x.alike(v, 6, &mut left));
        self.steps = self.steps.saturating_add((200_000 - left) as u32 / 8);
        at
    }

    /// Values given one by one or in arrays, together.
    fn flat(&mut self, args: &[V]) -> Vec<V> {
        let mut out = Vec::new();
        for a in args {
            match a {
                V::Obj(o) if &*o.class == "[" => {
                    let n = if let Data::List(l) = &*o.data.borrow() { l.len() } else { 0 };
                    if !self.room(n * VALUE) {
                        break;
                    }
                    out.extend(a.list());
                }
                a => out.push(a.clone()),
            }
        }
        out
    }

    fn static_field(&mut self, class: &str, name: &str, depth: usize) -> Option<V> {
        if depth > DEPTH || self.spent() {
            return None;
        }
        if let Some(v) = self.statics.get(&(Rc::from(class), Rc::from(name))) {
            return Some(v.clone());
        }
        let c = self.class(class)?;
        c.interfaces.iter().cloned().chain(c.parent.clone()).find_map(|p| {
            self.begin(&p, depth + 1);
            self.static_field(&p, name, depth + 1)
        })
    }

    /// A class' own start: its static fields' values.
    fn begin(&mut self, class: &str, depth: usize) {
        if depth > DEPTH || !self.begun.insert(class.into()) {
            return;
        }
        let Some(c) = self.class(class) else { return };
        if let Some(p) = c.parent.clone() {
            self.begin(&p, depth + 1);
        }
        for (name, desc, is_static) in &c.fields {
            if *is_static {
                let v = first(desc);
                self.statics.insert((c.name.clone(), name.clone()), v);
            }
        }
        if let Some(m) = c.methods.iter().position(|m| &*m.name == "<clinit>") {
            self.execute(&c, m, Vec::new(), depth + 1);
        }
    }

    /// A method by its name and type, in the class or those it is of.
    fn find(&mut self, class: &str, name: &str, desc: &str) -> Option<(Rc<Class>, usize)> {
        self.find_in(class, name, desc, FAMILY)
    }

    fn find_in(&mut self, class: &str, name: &str, desc: &str, left: usize) -> Option<(Rc<Class>, usize)> {
        let left = left.checked_sub(1)?;
        if self.spent() {
            return None;
        }
        let c = self.class(class)?;
        if let Some(k) = c.methods.iter().position(|m| &*m.name == name && &*m.desc == desc && !m.code.is_empty()) {
            return Some((c, k));
        }
        c.parent.iter().chain(&c.interfaces).find_map(|p| self.find_in(p, name, desc, left))
    }

    fn call_static(&mut self, class: &str, name: &str, desc: &str, args: Vec<V>, depth: usize) -> V {
        self.begin(class, depth);
        match self.find(class, name, desc) {
            Some((c, k)) => self.execute(&c, k, args, depth + 1),
            None => self.native(class, name, desc, args, depth),
        }
    }

    /// A method of an object; a lambda's only one, whatever its name.
    fn call_virtual(&mut self, m: &Member, mut args: Vec<V>, depth: usize) -> V {
        let Some(V::Obj(o)) = args.first().cloned() else { return self.native(&m.of, &m.name, &m.desc, args, depth) };
        if let Some((kind, to, caught)) = o.call() {
            // Its default methods (`andThen`…) are not known.
            if matches!(&*m.name, "andThen" | "compose" | "negate" | "identity") {
                return V::Unknown;
            }
            let all: Vec<V> = caught.into_iter().chain(args.drain(1..)).collect();
            return self.call_handle(kind, &to, all, depth + 1);
        }
        let class = o.class.clone();
        match self.find(&class, &m.name, &m.desc) {
            Some((c, k)) => self.execute(&c, k, args, depth + 1),
            None => self.native(&class, &m.name, &m.desc, args, depth),
        }
    }

    fn call_handle(&mut self, kind: u8, to: &Member, args: Vec<V>, depth: usize) -> V {
        if depth > DEPTH || self.spent() {
            return V::Unknown;
        }
        match kind {
            6 => self.call_static(&to.of, &to.name, &to.desc, args, depth),
            8 => {
                let o = self.make(&to.of, depth);
                let mut all = vec![o.clone()];
                all.extend(args);
                self.construct(to, all, depth);
                o
            }
            _ => self.call_virtual(to, args, depth),
        }
    }

    /// A new object, its fields not set yet.
    fn make(&mut self, class: &str, depth: usize) -> V {
        self.begin(class, depth);
        let mut fields = Vec::new();
        let mut next = Some(Rc::<str>::from(class));
        for _ in 0..FAMILY {
            let Some(c) = next.and_then(|n| self.class(&n)) else { break };
            let own: Vec<_> = c.fields.iter().filter(|f| !f.2).map(|f| (f.0.clone(), first(&f.1))).collect();
            fields.splice(0..0, own);
            self.steps = self.steps.saturating_add(fields.len() as u32 / 8);
            if fields.len() > STACK {
                return V::Unknown; // no class has so many
            }
            next = c.parent.clone();
        }
        self.object(Obj { class: class.into(), fields: RefCell::new(fields), data: RefCell::default() })
    }

    fn construct(&mut self, m: &Member, args: Vec<V>, depth: usize) {
        match self.class(&m.of).and_then(|c| Some((c.methods.iter().position(|x| x.name == m.name && x.desc == m.desc)?, c))) {
            Some((k, c)) => {
                self.execute(&c, k, args, depth + 1);
            }
            None => self.native_new(m, args),
        }
    }

    /// A constructor of Java's own classes (and of the libraries').
    fn native_new(&mut self, m: &Member, args: Vec<V>) {
        let Some(o) = args.first().and_then(V::obj).cloned() else { return };
        let rest = &args[1..];
        match &*m.of {
            "java/lang/Enum" => {
                o.set(&"name".into(), rest.first().cloned().unwrap_or_default());
                o.set(&"ordinal".into(), rest.get(1).cloned().unwrap_or_default());
            }
            "java/util/ArrayList" | "java/util/LinkedList" | "java/util/HashSet" | "java/util/LinkedHashSet" | "java/util/TreeSet" => {
                let items = rest.first().map(V::list).unwrap_or_default();
                if self.room(items.len() * VALUE) {
                    *o.data.borrow_mut() = Data::List(items);
                }
            }
            "java/util/HashMap" | "java/util/LinkedHashMap" | "java/util/TreeMap" | "java/util/EnumMap" | "java/util/IdentityHashMap" => {
                let pairs = rest.first().map(V::map).unwrap_or_default();
                if self.room(pairs.len() * VALUE * 2) {
                    *o.data.borrow_mut() = Data::Map(pairs);
                }
            }
            "java/lang/StringBuilder" => {
                let text = rest.first().and_then(V::text).unwrap_or_default().to_string();
                if self.room(text.len()) {
                    *o.data.borrow_mut() = Data::Text(text);
                }
            }
            n if n.starts_with("org/joml/Vector") => {
                let v: Vec<V> = match rest {
                    [V::Obj(from)] => from.fields.borrow().iter().map(|f| f.1.clone()).collect(),
                    [one] => vec![one.clone(); 3],
                    all => all.to_vec(),
                };
                for (name, v) in ["x", "y", "z", "w"].into_iter().zip(v) {
                    o.set(&name.into(), v);
                }
            }
            _ => {}
        }
    }

    /// A method of Java's own classes (and of the libraries').
    fn native(&mut self, class: &str, name: &str, desc: &str, args: Vec<V>, depth: usize) -> V {
        let num = |k: usize| args.get(k).and_then(V::number);
        let arg = |k: usize| args.get(k).cloned().unwrap_or_default();
        if class == "java/lang/Math" || class == "java/lang/StrictMath" {
            let Some(a) = num(0) else { return V::Unknown };
            let b = num(1).unwrap_or(0.0);
            let r = match name {
                "sin" => a.sin(),
                "cos" => a.cos(),
                "tan" => a.tan(),
                "atan2" => a.atan2(b),
                "sqrt" => a.sqrt(),
                "abs" => a.abs(),
                "floor" => a.floor(),
                "ceil" => a.ceil(),
                "round" => a.round(),
                "max" => a.max(b),
                "min" => a.min(b),
                "pow" => a.powf(b),
                "toRadians" => a.to_radians(),
                "toDegrees" => a.to_degrees(),
                _ => return V::Unknown,
            };
            return match takes(desc).1 {
                b'F' => V::Float(r as f32),
                b'I' => V::Int(r as i32),
                b'J' => V::Long(r as i64),
                _ => V::Double(r),
            };
        }
        match (class, name) {
            ("java/util/List" | "java/util/Set" | "com/google/common/collect/ImmutableList" | "com/google/common/collect/ImmutableSet" | "java/util/Arrays" | "com/google/common/collect/Lists" | "com/google/common/collect/Sets", "of" | "copyOf" | "asList" | "newArrayList" | "newHashSet") => {
                let items = match &args[..] {
                    [one] if !one.list().is_empty() => one.list(),
                    [V::Obj(o)] if matches!(*o.data.borrow(), Data::List(_)) => Vec::new(),
                    all => self.flat(all),
                };
                return self.list(items);
            }
            // `newEnumMap(map)`: a copy of it.
            ("com/google/common/collect/Maps", n) if n.starts_with("new") => {
                let pairs = arg(0).map();
                return if self.room(pairs.len() * VALUE * 2) { self.made("java/util/HashMap", Data::Map(pairs)) } else { V::Unknown };
            }
            ("com/google/common/collect/Lists" | "com/google/common/collect/Sets", n) if n.starts_with("new") => return self.list(Vec::new()),
            ("com/google/common/collect/ImmutableMap" | "com/google/common/collect/ImmutableBiMap", "builder") => {
                let b = self.made("com/google/common/collect/ImmutableMap$Builder", Data::Map(Vec::new()));
                self.built.extend(b.obj().cloned());
                return b;
            }
            ("com/google/common/collect/ImmutableList" | "com/google/common/collect/ImmutableSet", "builder") => return self.list(Vec::new()),
            ("java/util/Map" | "com/google/common/collect/ImmutableMap", "of") => {
                return self.made("java/util/HashMap", Data::Map(args.as_chunks::<2>().0.iter().map(|[k, v]| (k.clone(), v.clone())).collect()));
            }
            ("java/util/EnumSet", "allOf" | "noneOf") => {
                let V::Class(c) = arg(0) else { return V::Unknown };
                let all = if name == "allOf" { self.call_static(&c, "values", &format!("()[L{c};"), Vec::new(), depth).list() } else { Vec::new() };
                let s = self.list(all);
                if let V::Obj(o) = &s {
                    o.set(&"of".into(), V::Class(c));
                }
                return s;
            }
            ("java/util/EnumSet", "of") => {
                let items = self.flat(&args);
                return self.list(items);
            }
            ("java/util/stream/IntStream", "range") => {
                let (Some(a), Some(b)) = (num(0), num(1)) else { return V::Unknown };
                return self.list((a as i32..(b as i32).min((a as i32).saturating_add(10_000))).map(V::Int).collect());
            }
            ("java/lang/Float" | "java/lang/Integer" | "java/lang/Double" | "java/lang/Boolean" | "java/lang/Long", "valueOf") => return arg(0),
            ("java/util/function/UnaryOperator" | "java/util/function/Function", "identity") => return V::Unknown,
            ("java/lang/String", "valueOf") => return said(&arg(0)).map_or(V::Unknown, |s| self.words(s)),
            ("java/util/Objects", "requireNonNull" | "requireNonNullElse") => return arg(0),
            _ => {}
        }
        match &args[..] {
            // A number in its box.
            [n, rest @ ..] if n.number().is_some() => match name {
                "intValue" => V::Int(n.number().unwrap_or_default() as i32),
                "floatValue" => V::Float(n.number().unwrap_or_default() as f32),
                "doubleValue" => V::Double(n.number().unwrap_or_default()),
                "booleanValue" | "longValue" => n.clone(),
                "equals" => V::Int(rest.first().is_some_and(|o| o.same(n)) as i32),
                _ => V::Unknown,
            },
            [V::Class(_), ..] if name == "desiredAssertionStatus" => V::Int(0),
            [V::Str(s), rest @ ..] => self.of_text(s, name, rest),
            [V::Obj(o), rest @ ..] => self.of_object(&o.clone(), name, rest.to_vec(), depth),
            _ => V::Unknown,
        }
    }

    fn of_text(&mut self, s: &Rc<str>, name: &str, rest: &[V]) -> V {
        let other = rest.first().and_then(V::text);
        match (name, rest.first()) {
            ("equals", Some(o)) => V::Int((o.text() == Some(s)) as i32),
            ("length", _) => V::Int(s.encode_utf16().count() as i32),
            ("charAt", Some(k)) => k.number().and_then(|k| s.encode_utf16().nth(k as usize)).map_or(V::Unknown, |c| V::Int(c as i32)),
            ("indexOf", Some(V::Int(c))) => V::Int(s.encode_utf16().position(|x| x as i32 == *c).map_or(-1, |n| n as i32)),
            ("isEmpty", _) => V::Int(s.is_empty() as i32),
            ("hashCode", _) => V::Int(s.encode_utf16().fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(c as i32))),
            ("toString" | "intern", _) => V::Str(s.clone()),
            ("toLowerCase", _) => self.words(s.to_lowercase()),
            ("toUpperCase", _) => self.words(s.to_uppercase()),
            ("startsWith", _) if other.is_some() => V::Int(s.starts_with(other.unwrap_or_default()) as i32),
            ("endsWith", _) if other.is_some() => V::Int(s.ends_with(other.unwrap_or_default()) as i32),
            ("contains", _) if other.is_some() => V::Int(s.contains(other.unwrap_or_default()) as i32),
            ("concat", _) if other.is_some() => self.words(format!("{s}{}", other.unwrap_or_default())),
            _ => V::Unknown,
        }
    }

    /// A method of a list of `n`.
    fn of_list(&mut self, o: &Rc<Obj>, n: usize, name: &str, rest: &[V], depth: usize) -> V {
        let me = || V::Obj(o.clone());
        let arg = |k: usize| rest.get(k).cloned().unwrap_or_default();
        let with = |f: &mut dyn FnMut(&mut Vec<V>) -> V| if let Data::List(l) = &mut *o.data.borrow_mut() { f(l) } else { V::Unknown };
        match name {
            "add" | "addLast" if rest.len() == 1 => {
                if !self.room(VALUE) {
                    return V::Unknown;
                }
                with(&mut |l| {
                    l.push(arg(0));
                    V::Null
                });
                if &*o.class == "java/util/ArrayList" { V::Int(1) } else { me() }
            }
            "addAll" => {
                let more = arg(0).list();
                if !self.room(more.len() * VALUE) {
                    return V::Unknown;
                }
                with(&mut |l| {
                    l.extend_from_slice(&more);
                    V::Null
                });
                V::Int(1)
            }
            "size" => V::Int(n as i32),
            "isEmpty" => V::Int((n == 0) as i32),
            "hasNext" => V::Int((n > 0) as i32),
            "get" | "elementAt" => arg(0).number().map_or(V::Unknown, |k| with(&mut |l| l.get(k as usize).cloned().unwrap_or_default())),
            "getFirst" => with(&mut |l| l.first().cloned().unwrap_or_default()),
            "getLast" => with(&mut |l| l.last().cloned().unwrap_or_default()),
            "next" => with(&mut |l| if l.is_empty() { V::Unknown } else { l.remove(0) }),
            "contains" => V::Int(self.find_value(me().list().iter(), &arg(0)).is_some() as i32),
            "stream" | "build" | "toList" | "boxed" | "sequential" | "distinct" | "iterator" | "listIterator" | "asList" | "collect" => self.list(me().list()),
            "map" | "mapToObj" | "forEach" | "filter" | "anyMatch" | "allMatch" | "noneMatch" => {
                // A copy, and what comes of it, are there while the calls go on: one may come back to the same list.
                let lent = n * VALUE * 3;
                if !self.room(lent) {
                    return V::Unknown;
                }
                let mut out = Vec::new();
                for v in me().list() {
                    out.push((self.call_one(&arg(0), vec![v.clone()], depth), v));
                    if self.steps > STEPS {
                        break;
                    }
                }
                self.held -= lent;
                let yes = |r: &V| matches!(r, V::Int(n) if *n != 0);
                match name {
                    "forEach" => V::Unknown,
                    "filter" => self.list(out.into_iter().filter(|(r, _)| yes(r)).map(|(_, v)| v).collect()),
                    "anyMatch" => V::Int(out.iter().any(|(r, _)| yes(r)) as i32),
                    "allMatch" => V::Int(out.iter().all(|(r, _)| yes(r)) as i32),
                    "noneMatch" => V::Int(!out.iter().any(|(r, _)| yes(r)) as i32),
                    _ => self.list(out.into_iter().map(|(r, _)| r).collect()),
                }
            }
            _ => V::Unknown,
        }
    }

    /// A method of a map of `n`.
    fn of_map(&mut self, o: &Rc<Obj>, n: usize, name: &str, rest: &[V], depth: usize) -> V {
        let me = || V::Obj(o.clone());
        let arg = |k: usize| rest.get(k).cloned().unwrap_or_default();
        let with = |f: &mut dyn FnMut(&mut Pairs) -> V| if let Data::Map(m) = &mut *o.data.borrow_mut() { f(m) } else { V::Unknown };
        let key = matches!(name, "put" | "get" | "getOrDefault" | "containsKey" | "remove" | "computeIfAbsent");
        let at = if key { self.find_value(me().map().iter().map(|p| &p.0), &arg(0)) } else { None };
        let value = |at: usize| with(&mut |m| m.get(at).map(|p| p.1.clone()).unwrap_or_default());
        match name {
            "put" => {
                let had = at.map_or(V::Null, value);
                if at.is_none() && !self.room(VALUE * 2) {
                    return V::Unknown;
                }
                with(&mut |m| {
                    match at.and_then(|k| m.get_mut(k)) {
                        Some(p) => p.1 = arg(1),
                        None => m.push((arg(0), arg(1))),
                    }
                    V::Null
                });
                if o.class.ends_with("Builder") { me() } else { had }
            }
            "putAll" => {
                let more = arg(0).map();
                if !self.room(more.len() * VALUE * 2) {
                    return V::Unknown;
                }
                with(&mut |m| {
                    m.extend_from_slice(&more);
                    V::Null
                });
                me()
            }
            "get" => at.map_or(V::Null, value),
            "getOrDefault" => at.map_or(arg(1), value),
            "containsKey" => V::Int(at.is_some() as i32),
            "remove" => at.map_or(V::Null, |k| with(&mut |m| if k < m.len() { m.remove(k).1 } else { V::Null })),
            "clear" => {
                with(&mut |m| {
                    m.clear();
                    V::Null
                });
                V::Unknown
            }
            "computeIfAbsent" => match at {
                Some(k) => value(k),
                None => {
                    let v = self.call_one(&arg(1), vec![arg(0)], depth);
                    if self.room(VALUE * 2) {
                        with(&mut |m| {
                            m.push((arg(0), v.clone()));
                            V::Null
                        });
                    }
                    v
                }
            },
            "size" => V::Int(n as i32),
            "isEmpty" => V::Int((n == 0) as i32),
            "keySet" => self.list(me().map().into_iter().map(|p| p.0).collect()),
            "values" => self.list(me().map().into_iter().map(|p| p.1).collect()),
            "entrySet" => {
                let mut all = Vec::new();
                for (k, v) in me().map() {
                    let e = self.made("java/util/Map$Entry", Data::None);
                    if let V::Obj(e) = &e {
                        e.set(&"key".into(), k);
                        e.set(&"value".into(), v);
                    }
                    all.push(e);
                }
                self.list(all)
            }
            "forEach" => {
                let lent = n * VALUE * 2;
                if !self.room(lent) {
                    return V::Unknown;
                }
                for (k, v) in me().map() {
                    self.call_one(&arg(0), vec![k, v], depth);
                    if self.steps > STEPS {
                        break;
                    }
                }
                self.held -= lent;
                V::Unknown
            }
            "build" | "buildOrThrow" | "buildKeepingLast" | "entries" => me(),
            _ => V::Unknown,
        }
    }

    /// A method of an object whose class is Java's own.
    fn of_object(&mut self, o: &Rc<Obj>, name: &str, rest: Vec<V>, depth: usize) -> V {
        let many = match &*o.data.borrow() {
            Data::List(l) => Some((l.len(), false)),
            Data::Map(m) => Some((m.len(), true)),
            _ => None,
        };
        // What is done with many costs more.
        self.steps = self.steps.saturating_add(many.map_or(0, |(n, _)| n as u32 / 8));
        if self.spent() {
            return V::Unknown;
        }
        match many {
            Some((n, false)) => return self.of_list(o, n, name, &rest, depth),
            Some((n, true)) => return self.of_map(o, n, name, &rest, depth),
            None => {}
        }
        let me = || V::Obj(o.clone());
        let arg = |k: usize| rest.get(k).cloned().unwrap_or_default();
        match (&*o.class, name) {
            ("java/util/Map$Entry", "getKey") => o.field("key").unwrap_or_default(),
            ("java/util/Map$Entry", "getValue") => o.field("value").unwrap_or_default(),
            ("java/lang/StringBuilder", "append") => {
                let Some(s) = said(&arg(0)) else { return V::Unknown };
                if !self.room(s.len()) {
                    return V::Unknown;
                }
                if let Data::Text(t) = &mut *o.data.borrow_mut()
                    && t.len() + s.len() <= TEXT
                {
                    t.push_str(&s);
                }
                me()
            }
            ("java/lang/StringBuilder", "toString") => {
                let text = if let Data::Text(t) = &*o.data.borrow() { Some(t.clone()) } else { None };
                text.map_or(V::Unknown, |t| self.words(t))
            }
            (c, "x" | "y" | "z") if c.starts_with("org/joml/") => o.field(name).unwrap_or_default(),
            (c, "mul" | "add" | "sub") if c.starts_with("org/joml/Vector") => {
                let fields: Vec<(Rc<str>, V)> = o.fields.borrow().clone();
                for (k, (n, v)) in fields.iter().enumerate() {
                    let by = match &rest[..] {
                        [V::Obj(b)] => b.fields.borrow().get(k).and_then(|f| f.1.number()),
                        [one] => one.number(),
                        all => all.get(k).and_then(V::number),
                    };
                    let (Some(a), Some(b)) = (v.number(), by) else { return V::Unknown };
                    o.set(n, V::Float(match name { "mul" => a * b, "add" => a + b, _ => a - b } as f32));
                }
                me()
            }
            (_, "ordinal" | "name" | "toString") if o.field("ordinal").is_some() => o.field(if name == "ordinal" { "ordinal" } else { "name" }).unwrap_or_default(),
            (_, "equals") => V::Int(me().same(&arg(0)) as i32),
            _ => V::Unknown,
        }
    }

    fn call_one(&mut self, f: &V, args: Vec<V>, depth: usize) -> V {
        let Some((kind, to, caught)) = f.obj().and_then(|o| o.call()) else { return V::Unknown };
        self.call_handle(kind, &to, caught.into_iter().chain(args).collect(), depth + 1)
    }

    /// Runs a method: what it gives back, `Unknown` where it came to something not known.
    fn execute(&mut self, c: &Rc<Class>, method: usize, args: Vec<V>, depth: usize) -> V {
        if depth > DEPTH {
            return V::Unknown;
        }
        let m = &c.methods[method];
        if m.locals > STACK {
            return V::Unknown; // no method has so many
        }
        let (kinds, _) = takes(&m.desc);
        let mut locals = vec![V::Unknown; m.locals.max(args.len() * 2) + 2];
        let mut at = 0;
        for (k, v) in args.into_iter().enumerate() {
            let kind = if m.is_static { kinds.get(k) } else if k == 0 { None } else { kinds.get(k - 1) };
            locals[at] = v;
            at += if matches!(kind, Some(b'J' | b'D')) { 2 } else { 1 };
        }
        self.code(c, m, locals, depth).unwrap_or_default()
    }

    fn code(&mut self, c: &Rc<Class>, m: &Method, mut locals: Vec<V>, depth: usize) -> Option<V> {
        let code = &m.code;
        let mut s: Vec<V> = Vec::new();
        let mut pc = 0usize;
        loop {
            if self.spent() || s.len() > STACK {
                return None;
            }
            let op = *code.get(pc)?;
            let b = |k: usize| code.get(pc + k).copied();
            let u2 = |k: usize| Some((b(k)? as u16) << 8 | b(k + 1)? as u16);
            let mut next = pc + 1;
            let jump = |to: i32| usize::try_from(pc as i64 + to as i64).ok();
            match op {
                0x00 => {}
                0x01 => s.push(V::Null),
                0x02..=0x08 => s.push(V::Int(op as i32 - 3)),
                0x09 | 0x0a => s.push(V::Long(op as i64 - 9)),
                0x0b..=0x0d => s.push(V::Float(op as f32 - 11.0)),
                0x0e | 0x0f => s.push(V::Double(op as f64 - 14.0)),
                0x10 => {
                    s.push(V::Int(b(1)? as i8 as i32));
                    next += 1;
                }
                0x11 => {
                    s.push(V::Int(u2(1)? as i16 as i32));
                    next += 2;
                }
                0x12..=0x14 => {
                    let k = if op == 0x12 { b(1)? as u16 } else { u2(1)? };
                    next += if op == 0x12 { 1 } else { 2 };
                    s.push(match c.pool.get(k as usize)? {
                        Const::Int(n) => V::Int(*n),
                        Const::Float(n) => V::Float(*n),
                        Const::Long(n) => V::Long(*n),
                        Const::Double(n) => V::Double(*n),
                        Const::Str(_) => V::Str(c.text(k)?),
                        Const::Class(_) => V::Class(c.text(k)?),
                        _ => V::Unknown,
                    });
                }
                0x15..=0x19 => {
                    s.push(locals.get(b(1)? as usize)?.clone());
                    next += 1;
                }
                0x1a..=0x2d => s.push(locals.get(((op - 0x1a) % 4) as usize)?.clone()),
                // From an array.
                0x2e..=0x35 => {
                    let (k, a) = (s.pop()?, s.pop()?);
                    let one = a.obj().and_then(|o| if let Data::List(l) = &*o.data.borrow() { l.get(k.number()? as usize).cloned() } else { None });
                    s.push(one.unwrap_or_default());
                }
                0x36..=0x3a => {
                    *locals.get_mut(b(1)? as usize)? = s.pop()?;
                    next += 1;
                }
                0x3b..=0x4e => *locals.get_mut(((op - 0x3b) % 4) as usize)? = s.pop()?,
                0x4f..=0x56 => {
                    let (v, k, a) = (s.pop()?, s.pop()?, s.pop()?);
                    if let (Some(k), V::Obj(o)) = (k.number(), &a)
                        && let Data::List(l) = &mut *o.data.borrow_mut()
                        && let Some(p) = l.get_mut(k as usize)
                    {
                        *p = v;
                    }
                }
                0x57 => drop(s.pop()?),
                0x58 => {
                    // Two values, or one wide one.
                    if !matches!(s.pop()?, V::Long(_) | V::Double(_)) {
                        s.pop()?;
                    }
                }
                0x59 => s.push(s.last()?.clone()),
                0x5a => {
                    let (a, b) = (s.pop()?, s.pop()?);
                    s.extend([a.clone(), b, a]);
                }
                0x5b => {
                    let (a, b, d) = (s.pop()?, s.pop()?, s.pop()?);
                    s.extend([a.clone(), d, b, a]);
                }
                0x5c => {
                    if matches!(s.last()?, V::Long(_) | V::Double(_)) {
                        s.push(s.last()?.clone());
                    } else {
                        let n = s.len().checked_sub(2)?;
                        s.extend_from_within(n..);
                    }
                }
                0x5f => {
                    let n = s.len().checked_sub(2)?;
                    s.swap(n, n + 1);
                }
                0x60..=0x73 => {
                    let (y, x) = (s.pop()?, s.pop()?);
                    s.push(math((op - 0x60) / 4, &x, &y));
                }
                0x74..=0x77 => {
                    let v = s.pop()?;
                    s.push(match v {
                        V::Int(n) => V::Int(n.wrapping_neg()),
                        V::Long(n) => V::Long(n.wrapping_neg()),
                        V::Float(n) => V::Float(-n),
                        V::Double(n) => V::Double(-n),
                        _ => V::Unknown,
                    });
                }
                0x78..=0x83 => {
                    let (y, x) = (s.pop()?, s.pop()?);
                    s.push(match (x, y) {
                        (V::Int(x), V::Int(y)) => V::Int(match op {
                            0x78 => x.wrapping_shl(y as u32),
                            0x7a => x.wrapping_shr(y as u32),
                            0x7c => (x as u32).wrapping_shr(y as u32) as i32,
                            0x7e => x & y,
                            0x80 => x | y,
                            _ => x ^ y,
                        }),
                        _ => V::Unknown,
                    });
                }
                0x84 => {
                    if let V::Int(n) = locals.get_mut(b(1)? as usize)? {
                        *n = n.wrapping_add(b(2)? as i8 as i32);
                    }
                    next += 2;
                }
                0x85..=0x93 => {
                    let n = s.pop()?.number();
                    s.push(n.map_or(V::Unknown, |n| match op {
                        0x88 | 0x8b | 0x8e => V::Int(n as i32),
                        0x91 => V::Int(n as i32 as i8 as i32),
                        0x92 => V::Int(n as i32 as u16 as i32),
                        0x93 => V::Int(n as i32 as i16 as i32),
                        0x85 | 0x8c | 0x8f => V::Long(n as i64),
                        0x86 | 0x89 | 0x90 => V::Float(n as f32),
                        _ => V::Double(n),
                    }));
                }
                0x94..=0x98 => {
                    let (y, x) = (s.pop()?.number()?, s.pop()?.number()?);
                    s.push(V::Int(if x > y { 1 } else if x == y { 0 } else if x < y || op % 2 == 1 { -1 } else { 1 }));
                }
                0x99..=0x9e => {
                    let V::Int(v) = s.pop()? else { return None };
                    if holds(op - 0x99, v, 0) {
                        next = jump(u2(1)? as i16 as i32)?;
                    } else {
                        next += 2;
                    }
                }
                0x9f..=0xa4 => {
                    let (V::Int(y), V::Int(x)) = (s.pop()?, s.pop()?) else { return None };
                    if holds(op - 0x9f, x, y) {
                        next = jump(u2(1)? as i16 as i32)?;
                    } else {
                        next += 2;
                    }
                }
                0xa5 | 0xa6 => {
                    let (y, x) = (s.pop()?, s.pop()?);
                    if matches!(x, V::Unknown) || matches!(y, V::Unknown) {
                        return None;
                    }
                    let same = match (&x, &y) {
                        (V::Obj(a), V::Obj(b)) => Rc::ptr_eq(a, b),
                        _ => x.same(&y),
                    };
                    if same == (op == 0xa5) {
                        next = jump(u2(1)? as i16 as i32)?;
                    } else {
                        next += 2;
                    }
                }
                0xa7 => next = jump(u2(1)? as i16 as i32)?,
                0xaa | 0xab => {
                    let V::Int(v) = s.pop()? else { return None };
                    let mut p = (pc + 4) & !3;
                    let mut i4 = || {
                        let n = i32::from_be_bytes(code.get(p..p + 4)?.try_into().ok()?);
                        p += 4;
                        Some(n)
                    };
                    let mut to = i4()?;
                    if op == 0xaa {
                        let (low, high) = (i4()?, i4()?);
                        for k in low..=high {
                            let t = i4()?;
                            if k == v {
                                to = t;
                            }
                        }
                    } else {
                        for _ in 0..i4()? {
                            let (k, t) = (i4()?, i4()?);
                            if k == v {
                                to = t;
                            }
                        }
                    }
                    next = jump(to)?;
                }
                0xac..=0xb0 => return s.pop(),
                0xb1 => return Some(V::Null),
                0xb2 | 0xb3 => {
                    let f = c.member(u2(1)?)?;
                    next += 2;
                    self.begin(&f.of, depth);
                    if op == 0xb2 {
                        s.push(self.static_field(&f.of, &f.name, depth).unwrap_or_default());
                    } else {
                        self.statics.insert((f.of, f.name), s.pop()?);
                    }
                }
                0xb4 => {
                    let f = c.member(u2(1)?)?;
                    next += 2;
                    let o = s.pop()?;
                    s.push(o.obj().and_then(|o| o.field(&f.name)).unwrap_or_default());
                }
                0xb5 => {
                    let f = c.member(u2(1)?)?;
                    next += 2;
                    let (v, o) = (s.pop()?, s.pop()?);
                    if let V::Obj(o) = o {
                        o.set(&f.name, v);
                    }
                }
                0xb6..=0xb9 => {
                    let to = c.member(u2(1)?)?;
                    next += if op == 0xb9 { 4 } else { 2 };
                    let (kinds, back) = takes(&to.desc);
                    let n = kinds.len() + (op != 0xb8) as usize;
                    let args = s.split_off(s.len().checked_sub(n)?);
                    let v = match op {
                        0xb8 => self.call_static(&to.of, &to.name, &to.desc, args, depth),
                        0xb7 if &*to.name == "<init>" => {
                            self.construct(&to, args, depth);
                            V::Null
                        }
                        0xb7 => match self.find(&to.of, &to.name, &to.desc) {
                            Some((c, k)) => self.execute(&c, k, args, depth + 1),
                            None => self.native(&to.of, &to.name, &to.desc, args, depth),
                        },
                        _ => self.call_virtual(&to, args, depth),
                    };
                    if back != b'V' {
                        s.push(v);
                    }
                }
                0xba => {
                    let k = u2(1)?;
                    next += 4;
                    let Const::Dynamic(boot, _) = *c.pool.get(k as usize)? else { return None };
                    let to = c.member(k)?;
                    let n = takes(&to.desc).0.len();
                    let caught = s.split_off(s.len().checked_sub(n)?);
                    let (_, args) = c.boot.get(boot as usize)?;
                    let handle = args.iter().find_map(|a| match c.pool.get(*a as usize) {
                        Some(Const::Handle(kind, of)) => Some((*kind, c.member(*of)?)),
                        _ => None,
                    });
                    s.push(match (handle, &*to.name) {
                        (None, "makeConcatWithConstants") => {
                            let recipe = args.first().and_then(|a| c.text(*a))?;
                            let mut parts = caught.iter();
                            let mut out = Some(String::new());
                            for ch in recipe.chars() {
                                if ch == '\u{1}' {
                                    out = out.and_then(|t| Some(t + &said(parts.next()?)?)).filter(|t| t.len() <= TEXT);
                                } else if let Some(t) = out.as_mut() {
                                    t.push(ch);
                                }
                            }
                            out.map_or(V::Unknown, |t| self.words(t))
                        }
                        (Some((kind, of)), _) => self.made("()", Data::Call(kind, of, caught)),
                        _ => V::Unknown,
                    });
                }
                0xbb => {
                    let name = c.text(u2(1)?)?;
                    next += 2;
                    s.push(self.make(&name, depth));
                }
                0xbc | 0xbd => {
                    let n = s.pop()?.number()? as usize;
                    next += if op == 0xbc { 1 } else { 2 };
                    if n > 100_000 || self.held + n * VALUE > HELD {
                        return None;
                    }
                    let empty = if op == 0xbc { V::Int(0) } else { V::Null };
                    let empty = if op == 0xbc && b(1)? == 6 { V::Float(0.0) } else { empty };
                    s.push(self.made("[", Data::List(vec![empty; n])));
                }
                0xbe => {
                    let a = s.pop()?;
                    let len = a.obj().map_or(0, |o| if let Data::List(l) = &*o.data.borrow() { l.len() } else { 0 });
                    s.push(V::Int(len as i32));
                }
                0xc0 => next += 2,
                0xc1 => {
                    let name = c.text(u2(1)?)?;
                    next += 2;
                    let is = match s.pop()? {
                        V::Obj(o) => {
                            let mut k = Some(o.class.clone());
                            let mut is = false;
                            for _ in 0..FAMILY {
                                let Some(n) = k else { break };
                                is |= n == name;
                                k = self.class(&n).and_then(|c| c.parent.clone());
                            }
                            is
                        }
                        V::Null => false,
                        _ => return None,
                    };
                    s.push(V::Int(is as i32));
                }
                0xc2 | 0xc3 => drop(s.pop()?),
                0xc4 => {
                    // A wide number of a local.
                    let (what, n) = (b(1)?, u2(2)? as usize);
                    next += 3;
                    match what {
                        0x15..=0x19 => s.push(locals.get(n)?.clone()),
                        0x36..=0x3a => *locals.get_mut(n)? = s.pop()?,
                        0x84 => {
                            if let V::Int(v) = locals.get_mut(n)? {
                                *v = v.wrapping_add(u2(4)? as i16 as i32);
                            }
                            next += 2;
                        }
                        _ => return None,
                    }
                }
                0xc6 | 0xc7 => {
                    let v = s.pop()?;
                    if matches!(v, V::Unknown) {
                        return None;
                    }
                    if matches!(v, V::Null) == (op == 0xc6) {
                        next = jump(u2(1)? as i16 as i32)?;
                    } else {
                        next += 2;
                    }
                }
                _ => return None,
            }
            pc = next;
        }
    }
}

/// A field's value before it is set.
fn first(desc: &str) -> V {
    match desc.as_bytes().first() {
        Some(b'I' | b'Z' | b'B' | b'C' | b'S') => V::Int(0),
        Some(b'J') => V::Long(0),
        Some(b'F') => V::Float(0.0),
        Some(b'D') => V::Double(0.0),
        _ => V::Null,
    }
}

/// A value in words, as Java puts it in a text.
fn said(v: &V) -> Option<String> {
    match v {
        V::Str(s) => Some(s.to_string()),
        V::Int(n) => Some(n.to_string()),
        V::Long(n) => Some(n.to_string()),
        V::Null => Some("null".into()),
        V::Obj(o) => match o.field("name") {
            Some(V::Str(s)) if o.field("ordinal").is_some() => Some(s.to_string()),
            _ => None,
        },
        _ => None,
    }
}

fn holds(how: u8, x: i32, y: i32) -> bool {
    match how {
        0 => x == y,
        1 => x != y,
        2 => x < y,
        3 => x >= y,
        4 => x > y,
        _ => x <= y,
    }
}

/// Add, take, times, by, what is left.
fn math(how: u8, x: &V, y: &V) -> V {
    match (x, y) {
        (V::Int(x), V::Int(y)) => match how {
            0 => V::Int(x.wrapping_add(*y)),
            1 => V::Int(x.wrapping_sub(*y)),
            2 => V::Int(x.wrapping_mul(*y)),
            3 if *y != 0 => V::Int(x.wrapping_div(*y)),
            4 if *y != 0 => V::Int(x.wrapping_rem(*y)),
            _ => V::Unknown,
        },
        (V::Long(x), V::Long(y)) => match how {
            0 => V::Long(x.wrapping_add(*y)),
            1 => V::Long(x.wrapping_sub(*y)),
            2 => V::Long(x.wrapping_mul(*y)),
            _ => V::Unknown,
        },
        (V::Float(x), V::Float(y)) => V::Float(match how {
            0 => x + y,
            1 => x - y,
            2 => x * y,
            3 => x / y,
            _ => x % y,
        }),
        (V::Double(x), V::Double(y)) => V::Double(match how {
            0 => x + y,
            1 => x - y,
            2 => x * y,
            3 => x / y,
            _ => x % y,
        }),
        _ => V::Unknown,
    }
}

/// How long the longest method of type `desc` is, of a class file's static ones.
pub fn longest(data: &[u8], desc: &str) -> usize {
    Class::parse(data).map_or(0, |c| c.methods.iter().filter(|m| m.is_static && &*m.desc == desc).map(|m| m.code.len()).max().unwrap_or(0))
}

/// How long the instruction at `pc` is.
fn step(code: &[u8], pc: usize) -> Option<usize> {
    let u4 = |at: usize| Some(u32::from_be_bytes(code.get(at..at + 4)?.try_into().ok()?));
    let pad = (pc + 4) & !3; // where a switch's numbers begin
    Some(match *code.get(pc)? {
        0x10 | 0x12 | 0x15..=0x19 | 0x36..=0x3a | 0xa9 | 0xbc => 2,
        0x11 | 0x13 | 0x14 | 0x84 | 0x99..=0xa8 | 0xb2..=0xb8 | 0xbb | 0xbd | 0xc0 | 0xc1 | 0xc6 | 0xc7 => 3,
        0xc5 => 4,
        0xb9 | 0xba | 0xc8 | 0xc9 => 5,
        0xc4 => if code.get(pc + 1) == Some(&0x84) { 6 } else { 4 },
        0xaa => (pad + 12 - pc).checked_add((u4(pad + 8)?.wrapping_sub(u4(pad + 4)?) as usize).checked_add(1)?.checked_mul(4)?)?,
        0xab => (pad + 8 - pc).checked_add((u4(pad + 4)? as usize).checked_mul(8)?)?,
        _ => 1,
    })
}

/// Which of `names` a class file's code tells together with `set`: the only one it has, or the only one in the method that
/// says `set` or in those of the class that it calls. A name may be said as a file's ("geo/robes.geo.json").
pub fn beside(data: &[u8], set: &str, names: &HashSet<String>) -> Option<String> {
    // Looked at closely only where it can be.
    if !data.windows(set.len()).any(|w| w == set.as_bytes()) {
        return None;
    }
    let c = Class::parse(data)?;
    let name = |t: &str| t.rsplit(['/', ':']).next().and_then(|t| t.split('.').next()).unwrap_or_default().to_string();
    // What each method says, and which methods of the class it calls.
    let said: Vec<(HashSet<String>, HashSet<usize>)> = c.methods.iter().map(|m| {
        let (mut says, mut calls, mut pc) = (HashSet::new(), HashSet::new(), 0);
        while let Some(n) = step(&m.code, pc) {
            let k = |n: usize| m.code.get(pc + 1..pc + 1 + n).map(|b| b.iter().fold(0u16, |a, b| a << 8 | u16::from(*b)));
            match m.code[pc] {
                op @ (0x12 | 0x13) => {
                    let k = k(op as usize - 0x11).filter(|k| matches!(c.pool.get(*k as usize), Some(Const::Str(_))));
                    says.extend(k.and_then(|k| c.text(k)).map(|t| name(&t)));
                }
                0xb6..=0xb8 => {
                    let to = k(2).and_then(|k| c.member(k)).filter(|to| to.of == c.name);
                    calls.extend(to.and_then(|to| c.methods.iter().position(|m| m.name == to.name && m.desc == to.desc)));
                }
                _ => {}
            }
            pc += n;
        }
        (says, calls)
    }).collect();
    let only = |of: &mut dyn Iterator<Item = &String>| {
        let all: HashSet<&String> = of.filter(|n| names.contains(*n)).collect();
        if all.len() == 1 { all.into_iter().next().cloned() } else { None }
    };
    if !said.iter().any(|s| s.0.contains(set)) {
        return None;
    }
    only(&mut said.iter().flat_map(|s| &s.0)).or_else(|| {
        said.iter().filter(|s| s.0.contains(set)).find_map(|(says, calls)| only(&mut says.iter()).or_else(|| only(&mut calls.iter().flat_map(|k| &said[*k].0))))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A class of one static method (`desc`), its code and constants as they lie in a class file.
    fn class(desc: &str, code: &[u8], more: &[&[u8]]) -> Vec<u8> {
        let text = |t: &str| [&[1u8][..], &(t.len() as u16).to_be_bytes(), t.as_bytes()].concat();
        let mut pool = vec![text("T"), vec![7, 0, 1], text("f"), text(desc), text("Code")];
        pool.extend(more.iter().map(|m| m.to_vec()));
        let mut out = vec![0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 65];
        out.extend((pool.len() as u16 + 1).to_be_bytes());
        out.extend(pool.concat());
        out.extend([0, 1, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1]); // access, this, no parent, no interfaces, no fields, one method
        out.extend([0, 9, 0, 3, 0, 4, 0, 1, 0, 5]);
        out.extend((code.len() as u32 + 12).to_be_bytes());
        out.extend([0, 8, 0, 8]);
        out.extend((code.len() as u32).to_be_bytes());
        out.extend(code);
        out.extend([0, 0, 0, 0, 0, 0]);
        out
    }

    fn run(desc: &str, code: &[u8], more: &[&[u8]]) -> V {
        run_by(desc, code, more).0
    }

    fn run_by(desc: &str, code: &[u8], more: &[&[u8]]) -> (V, Java<'static>) {
        let bytes = class(desc, code, more);
        let mut java = Java::new(move |n: &str| (n == "T").then(|| bytes.clone()));
        assert_eq!(java.makers("T", desc), ["f"]);
        (java.run("T", "f", desc), java)
    }

    /// Broken or made to harm: no class file brings the program down, or keeps it for long.
    #[test]
    fn made_to_harm() {
        let text = |t: &str| [&[1u8][..], &(t.len() as u16).to_be_bytes(), t.as_bytes()].concat();
        // A class that is named by itself (6), two that name each other (7, 8): told of by nothing.
        assert!(matches!(run("()I", &[0xbb, 0, 6, 0xac], &[&[7, 0, 6], &[7, 0, 8], &[8, 0, 7]]), V::Unknown));
        assert!(matches!(run("()I", &[0x12, 7, 0xac], &[&[7, 0, 6], &[7, 0, 8], &[8, 0, 7]]), V::Unknown));
        // Values put on one another without an end.
        let (v, java) = run_by("()I", &[0x03, 0xa7, 0xff, 0xff], &[]);
        assert!(matches!(v, V::Unknown) && (STACK as u32..STEPS / 10).contains(&java.steps), "{}", java.steps);
        // Arrays of a hundred thousand, one after another, all kept in one another's place.
        let arrays = [0x12, 6, 0xbd, 0, 2, 0xa7, 0xff, 0xfb];
        let t = Instant::now();
        let (v, java) = run_by("()I", &arrays, &[&[3, 0, 1, 0x86, 0xA0]]);
        assert!(matches!(v, V::Unknown) && java.held > HELD / 2 && java.held <= HELD, "{}", java.held);
        // A list put into itself, each time twice as long; a list that does itself to each of its own.
        let list = || -> Vec<Vec<u8>> {
            vec![text("java/util/ArrayList"), vec![7, 0, 6], text("<init>"), text("()V"), vec![12, 0, 8, 0, 9], vec![10, 0, 7, 0, 10], // 6..11
                text("addAll"), text("(Ljava/util/Collection;)Z"), vec![12, 0, 12, 0, 13], vec![10, 0, 7, 0, 14], // 12..15
                text("add"), text("(Ljava/lang/Object;)Z"), vec![12, 0, 16, 0, 17], vec![10, 0, 7, 0, 18], // 16..19
            ]
        };
        let pool = list();
        let refs: Vec<&[u8]> = pool.iter().map(|p| &p[..]).collect();
        let twice = [0xbb, 0, 7, 0x59, 0xb7, 0, 11, 0x4b, 0x2a, 0x2a, 0xb6, 0, 19, 0x57, 0x2a, 0x2a, 0xb6, 0, 15, 0x57, 0xa7, 0xff, 0xfa];
        let (v, java) = run_by("()I", &twice, &refs);
        assert!(matches!(v, V::Unknown) && java.held > HELD && java.held < HELD * 3, "{}", java.held);
        assert!(t.elapsed() < TIME * 3, "{:?}", t.elapsed());
    }

    /// A lambda that asks the list to do it to each of the list again; a map put into itself.
    #[test]
    fn into_itself() {
        let mut java = Java::new(|_| None);
        let member = |of: &str, name: &str, desc: &str| Member { of: of.into(), name: name.into(), desc: desc.into() };
        let l = java.list(vec![V::Int(1), V::Int(2)]);
        let V::Obj(list) = &l else { panic!() };
        // It is given the list and itself, then what is in the list: `forEach` of the list with itself.
        let call = java.made("()", Data::None);
        let V::Obj(c) = &call else { panic!() };
        *c.data.borrow_mut() = Data::Call(5, member("java/util/List", "forEach", "(Ljava/util/function/Consumer;)V"), vec![l.clone(), call.clone()]);
        java.until = Instant::now() + TIME;
        let t = Instant::now();
        assert!(matches!(java.of_object(list, "forEach", vec![call.clone()], 0), V::Unknown));
        // A lambda that calls itself.
        let own = java.made("()", Data::None);
        let V::Obj(o) = &own else { panic!() };
        *o.data.borrow_mut() = Data::Call(5, member("x", "run", "()V"), vec![own.clone()]);
        java.steps = 0;
        assert!(matches!(java.call_one(&own, Vec::new(), 0), V::Unknown));
        // One that makes its own object a list while it is called.
        let to_list = java.made("()", Data::None);
        let V::Obj(o) = &to_list else { panic!() };
        *o.data.borrow_mut() = Data::Call(7, member("java/util/ArrayList", "<init>", "()V"), vec![to_list.clone()]);
        java.call_one(&to_list, Vec::new(), 0);
        let m = java.made("java/util/HashMap", Data::Map(vec![(V::Int(1), V::Int(2))]));
        let V::Obj(map) = &m else { panic!() };
        (java.steps, java.held) = (0, 0);
        for _ in 0..60 {
            java.of_object(map, "putAll", vec![m.clone()], 0);
        }
        assert!(m.map().len() * VALUE * 2 <= HELD && java.spent());
        assert!(t.elapsed() < TIME * 3, "{:?}", t.elapsed());
    }

    /// Two objects of many fields that hold each other's likes: compared no longer than is paid for; a class whose own start
    /// and whose parents are itself.
    #[test]
    fn round_and_round() {
        let mut java = Java::new(|_| None);
        let twin = |java: &mut Java| -> V {
            let mut last = V::Int(1);
            for _ in 0..8 {
                let fields = (0..100).map(|k| (Rc::from(format!("f{k}")), last.clone())).collect();
                last = java.object(Obj { class: "T".into(), fields: RefCell::new(fields), data: RefCell::default() });
            }
            last
        };
        let (a, b) = (twin(&mut java), twin(&mut java));
        assert!(!a.same(&b), "too much to look at");
        // A method that calls itself.
        assert!(matches!(run("()I", &[0xb8, 0, 6, 0xac], &[&[10, 0, 2, 0, 7], &[12, 0, 3, 0, 4]]), V::Unknown));
        // T is of T, twice over.
        let mut c = class("()I", &[0xb2, 0, 6, 0xac], &[&[9, 0, 2, 0, 7], &[12, 0, 3, 0, 4]]);
        let at = c.windows(4).position(|w| w == [0, 1, 0, 2]).unwrap();
        c.splice(at + 4..at + 8, [0, 2, 0, 2, 0, 2, 0, 2]);
        let mut java = Java::new(move |n: &str| (n == "T").then(|| c.clone()));
        let t = Instant::now();
        assert!(matches!(java.run("T", "f", "()I"), V::Unknown) && t.elapsed() < TIME * 2);
        // A method's bytes said to lie past its own: not read.
        let mut c = class("()I", &[0x03, 0xac], &[]);
        let n = c.len();
        c[n - 8 - 8 - 4..n - 8 - 8].copy_from_slice(&[0, 0, 0, 1]);
        assert!(Class::parse(&c).is_none_or(|c| c.methods[0].code.len() <= 2));
    }

    /// Counting to ten in a loop; numbers; a loop with no end stops; what is not known is not made up.
    #[test]
    fn runs() {
        let count = [0x03, 0x3b, 0x1a, 0x10, 10, 0xa2, 0, 9, 0x84, 0, 1, 0xa7, 0xff, 0xf7, 0x1a, 0xac];
        assert!(matches!(run("()I", &count, &[]), V::Int(10)));
        // 2.5 (constant 6) twice over, as a float.
        let half = [&[4u8][..], &2.5f32.to_bits().to_be_bytes()].concat();
        let mul = [0x12, 6, 0x0d, 0x6a, 0xae];
        assert!(matches!(run("()F", &mul, &[&half]), V::Float(v) if v == 5.0));
        assert!(matches!(run("()I", &[0xa7, 0, 0], &[]), V::Unknown), "round and round");
        assert!(matches!(run("()I", &[0xfe], &[]), V::Unknown), "no such thing");
        assert!(Class::parse(b"not a class").is_none() && Class::parse(&class("()I", &count, &[])[..40]).is_none());
        assert_eq!(takes("(IJ[FLjava/lang/String;Z)F"), (vec![b'I', b'J', b'L', b'L', b'Z'], b'F'));
    }

    /// A map made of another holds what that one does (which parts each piece of armour has); made of a class, nothing.
    #[test]
    fn a_map_of_a_map() {
        let mut java = Java::new(|_| None);
        let of = java.made("java/util/HashMap", Data::Map(vec![(V::Int(1), V::Int(2))]));
        let mut copy = |arg: V| java.native("com/google/common/collect/Maps", "newEnumMap", "(Ljava/util/Map;)Ljava/util/EnumMap;", vec![arg], 0).map();
        assert!(matches!(copy(of)[..], [(V::Int(1), V::Int(2))]));
        assert!(copy(V::Class("T".into())).is_empty());
    }
}
