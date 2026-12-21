# Texts of src/starter.rs: a first start with mods (a new installation in the official Minecraft Launcher with a
# mod loader and a few mods), a starting set of mods for a loader that has none yet, and the warning that the
# launcher is about to start another installation than the one Modivi checks.

## The launcher's own words, exactly as the official Minecraft Launcher shows them in this language: its big
## button, and the names of the two installations it always has (the newest release, the newest snapshot).
starter-play = Играть
starter-latest-release = Последняя версия
starter-latest-snapshot = Последний снапшот

## A first start with mods: a card on the first page when the launcher has no mod loader at all.
## .text: under the title; .button: the green button (it opens «Подобрать моды» at the loader, Fabric picked);
## .tip: the button's hover text.
starter-start = Начать играть с модами
    .text = Ответь на пару вопросов — Modivi поставит загрузчик модов и подберёт моды. В лаунчере появится новая установка с модами.
    .button = { quiz-title }
    .tip = Fabric и моды для скорости уже отмечены: можно сразу нажать «Дальше» и «Поставить». Перед установкой я ещё спрошу.
# What a first start with mods gives: three short lines with a tick, under the card.
starter-gain-fast = Больше кадров, игра плавнее
starter-gain-safe = Другие установки и миры останутся как есть
starter-gain-undo = Всё можно вернуть
# No game version fits. $loader: Fabric or Quilt.
starter-not-ready = Для { $loader } пока нет подходящей версии игры

## The launcher has never been opened on this computer. .open: the button that opens it; .get: when it is not
## installed either.
starter-first = Сначала открой лаунчер Minecraft
    .text = Похоже, лаунчер Minecraft здесь ещё ни разу не открывали. Открой его, войди в свой аккаунт и закрой. После этого Modivi сможет поставить моды.
    .open = Открыть лаунчер
    .get = А если лаунчера нет, установи его с сайта minecraft.net или из Microsoft Store.

## A game that has a mod loader but no mods yet: .button opens «Подобрать моды». $loader: the loader's name.
starter-set = Модов пока нет
    .text = Modivi подберёт моды для { $loader }: для скорости, красоты, удобства и игры с друзьями, — а ты отметишь, какие ставить.
    .button = { quiz-title }
    .find = Найти другие моды

## A line of the log. $install: the new installation's name; $loader, $version: the loader in it.
starter-added = В лаунчере появилась установка «{ $install }» с { $loader } { $version }

## The launcher would start another installation than the one Modivi checks: a problem on the first page.
## $now: the installation the launcher has chosen, as it names it; $want: the one of the game Modivi checks.
starter-wrong-plain = Лаунчер запустит игру без модов: в нём выбрана установка «{ $now }», а Modivi проверяет «{ $want }».
starter-wrong-other = Лаунчер запустит другую установку: в нём выбрана «{ $now }», а Modivi проверяет «{ $want }».
# There is no installation for the game Modivi checks. $game: that game, as the list on the first page names it.
starter-wrong-plain-none = Лаунчер запустит игру без модов: в нём выбрана установка «{ $now }», а установки для игры { $game } нет.
starter-wrong-other-none = Лаунчер запустит другую установку: в нём выбрана «{ $now }», а установки для игры { $game } нет.
# The button: pick the installation that is there, or add one when there is none.
starter-wrong-pick = Выбрать «{ $want }»
starter-wrong-add = Добавить в лаунчер
# The launcher is open, so Modivi does not touch its files: what to do, in the launcher's own words.
starter-wrong-by-hand = Закрой лаунчер, и Modivi выберет её сам. Или выбери сам: в лаунчере слева от кнопки «{ starter-play }» нажми на название установки, выбери «{ $want }» и нажми «{ starter-play }». Лаунчер запомнит выбор.
starter-wrong-close = Закрой лаунчер Minecraft, и Modivi добавит установку сам.
# A line of the log after the button. $name: the installation.
starter-picked = В лаунчере выбрана установка «{ $name }»
# The launcher is open while its file was to be changed (the installation it starts, the loader, the memory).
starter-pick-open = лаунчер Minecraft открыт: закрой его и нажми ещё раз
