# Texts of src/stage.rs: what an update left as it was, and why.

# Mods left as they were because a file they need did not download. $names: these mods; $lost: what did not download.
stage-lost = { $what ->
    [new] Not installed: { $names }. Did not download: { $lost }, and it does not work without that.
   *[old] Left as it was: { $names }. Did not download: { $lost }, and the new versions do not work without it.
}
# Mods left as they were because their new files, once downloaded, would bring a problem. $names: these mods; $problem: the problem, a sentence.
stage-problem = { $what ->
    [new] Not installed: { $names }. The downloaded files have a problem. { $problem }
   *[old] Left as it was: { $names }. The downloaded files have a problem. { $problem }
}
# Mods left as they were because the file of a mod they need could not be replaced. $names: these mods; $name: that mod.
stage-busy = { $what ->
    [new] Not installed: { $names }. The new version of “{ $name }” is needed, and it could not be put in.
   *[old] Left as it was: { $names }. They need the new version of “{ $name }”, and it could not be put in.
}
# Mods that were to be switched off for updates, which did not go in after all. $names: these mods.
stage-idle = Left on: { $names }. The updates it was to be switched off for did not go in.
# A move to another version of the game did not happen: files did not download. $lost: which.
stage-move-lost = The game stays on its old version, and nothing has changed. Did not download: { $lost }.
# The same: the new files, once downloaded, would bring a problem. $problem: the problem, a sentence.
stage-move-problem = The game stays on its old version, and nothing has changed. The downloaded files have a problem. { $problem }
