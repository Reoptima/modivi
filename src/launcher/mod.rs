//! The launchers: the official one's files, the games of other launchers, the first start with mods and «Подобрать
//! моды».

pub mod beside;
pub mod fresh;
pub mod official;
pub mod others;
pub mod prism;
pub mod quiz;
pub mod quiz_view;
pub mod starter;
pub mod starter_view;

/// Every game besides the versions in the official launcher's folder `home`: its installations with a game folder of
/// their own (`starter::own_folders`), then the other launchers' games (`others::all`).
pub fn games(home: &std::path::Path) -> Vec<others::Instance> {
    let mut list = starter::own_folders(home);
    list.extend(others::all());
    list
}
