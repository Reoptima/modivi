//! What Modivi knows about a game: its folder read (mods, packs, shaders, crashes, worlds), the checks, the mods'
//! settings, the history of changes and the room the game takes.

pub(crate) mod ahead;
pub mod amend;
pub mod care;
pub(crate) mod causes;
pub mod changes;
pub mod checks;
pub(crate) mod classes;
pub mod config;
pub mod crash;
pub mod doing;
pub mod dropped;
pub mod enable;
pub(crate) mod install;
pub mod intact;
pub mod jar;
pub mod keys;
pub mod keys_view;
pub(crate) mod last_good;
pub(crate) mod linked;
pub mod model;
pub(crate) mod moving;
pub mod options;
#[cfg(test)]
pub(crate) mod popular;
pub mod prefs;
pub mod rollback;
pub mod scan;
pub mod server;
pub mod shaders;
pub mod space;
pub mod speed;
pub(crate) mod together;
pub mod variants;
pub mod version;
pub mod version_file;
pub mod wait;
