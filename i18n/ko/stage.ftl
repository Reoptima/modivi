# Texts of src/stage.rs: what an update left as it was, and why.

# Mods left as they were because a file they need did not download. $names: these mods; $lost: what did not download.
stage-lost = { $what ->
    [new] 설치하지 않았습니다: { $names }. 다운로드하지 못했습니다: { $lost }. 이것이 없으면 작동하지 않습니다.
   *[old] 그대로 두었습니다: { $names }. 다운로드하지 못했습니다: { $lost }. 이것이 없으면 새 버전이 작동하지 않습니다.
}
# Mods left as they were because their new files, once downloaded, would bring a problem. $names: these mods; $problem: the problem, a sentence.
stage-problem = { $what ->
    [new] 설치하지 않았습니다: { $names }. 다운로드한 파일에서 문제가 발견되었습니다. { $problem }
   *[old] 그대로 두었습니다: { $names }. 다운로드한 파일에서 문제가 발견되었습니다. { $problem }
}
# Mods left as they were because the file of a mod they need could not be replaced. $names: these mods; $name: that mod.
stage-busy = { $what ->
    [new] 설치하지 않았습니다: { $names }. ‘{ $name }’의 새 버전이 필요한데 넣지 못했습니다.
   *[old] 그대로 두었습니다: { $names }. ‘{ $name }’의 새 버전이 필요한데 넣지 못했습니다.
}
# Mods that were to be switched off for updates, which did not go in after all. $names: these mods.
stage-idle = 켜진 채로 두었습니다: { $names }. 이것을 꺼야 했던 업데이트가 들어가지 않았습니다.
# A move to another version of the game did not happen: files did not download. $lost: which.
stage-move-lost = 게임은 이전 버전 그대로이고 아무것도 바뀌지 않았습니다. 다운로드하지 못함: { $lost }.
# The same: the new files, once downloaded, would bring a problem. $problem: the problem, a sentence.
stage-move-problem = 게임은 이전 버전 그대로이고 아무것도 바뀌지 않았습니다. 다운로드한 파일에서 문제가 발견되었습니다. { $problem }
