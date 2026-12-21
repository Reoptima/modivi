# Texts of src/world/hint_view.rs: the question before a hint the game does not give.

# $name: the block to find. .text: $n, how many blocks are asked about (1: this one).
hint_view-blocks = Искать «{ $name }» по всему миру?
    .text = Такой подсказки в игре нет: Modivi прочитает все чанки этого измерения, которые игра уже создала, и покажет на карте, { $n ->
        [1] где лежит этот блок. Это может отнять радость найти его самому.
       *[other] где лежат эти блоки. Это может отнять радость найти их самому.
    }
hint_view-blocks-go = Искать
# Several blocks asked about at once: they are named under it, each on a line of its own, the first few.
hint_view-blocks-many = Искать выбранные блоки по всему миру?
# After the ones named: how many more there are.
hint_view-blocks-more = и ещё { $n }
# The question before telling what the game will put in containers nobody opened yet (`world/loot`).
hint_view-loot = Узнать, что лежит в неоткрытых хранилищах?
    .text = Такой подсказки в игре нет: Modivi посчитает добычу так же, как игра, когда хранилище откроют, и покажет её в окне хранилища, при наведении в 3D и в поиске вещей. Это может отнять радость найти её самому.
hint_view-loot-go = Узнать
hint_view-no = Не надо
hint_view-once = Если согласишься, больше не спрошу, пока этот мир открыт.
# The main button's tip while it waits.
hint_view-wait = Подожди несколько секунд и реши, нужна ли подсказка
