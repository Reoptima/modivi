# Texts of src/world/trader_view.rs: a trader's window, and the list of what comes next.

world_trader_view-xp = Опыт { $n }, следующий уровень — на { $next }
world_trader_view-for = Цены для игрока:
world_trader_view-cured = После лечения от зомби
    .tip = Если зомби превратит этого жителя в зомби-жителя, а этот игрок вылечит его слабостью и золотым яблоком, житель снизит ему цены. Товары останутся те же. Второе лечение ничего не добавит.
    .note = сразу после лечения
world_trader_view-none-yet = Товаров ещё нет: игра выберет их, когда с жителем поговорят.
world_trader_view-now = сейчас
world_trader_view-first = первые товары, игра их ещё не выбрала
world_trader_view-opens = откроется на { $n } опыта
world_trader_view-ahead = { world_find-ahead }
    .tip = Какие товары будут на следующих уровнях
# $work: the villager's profession.
world_trader_view-ahead-note = Такими товары будут, если до уровня первым дорастёт этот житель. Если раньше дорастёт другой ({ $work }), эти товары достанутся ему.
world_trader_view-checked = Посчитано по зерну мира и сверено с жителями: всё совпало.
world_trader_view-likely = Посчитано по зерну мира. Сверить пока не с кем.
world_trader_view-wrong = Жители этого мира предлагают не то, что выходит по зерну: похоже, товары меняет мод. Показано, что может выпасть.
world_trader_view-unknown = Товары следующих уровней игра выберет, когда житель до них дорастёт: в этой версии их заранее не узнать.
world_trader_view-vague = Ещё один товар заранее не узнать.
world_trader_view-possible = Выпадет { $n } из этих:
world_trader_view-chance = { $name }: { $n } %
world_trader_view-saved = Как на последнем сохранении мира.
# An offer in words.
world_trader_view-takes = Берёт: { $list }
world_trader_view-kept = Через 25 игровых дней: { $n }
world_trader_view-demand = Подорожало: это много покупали
world_trader_view-likes = Скидка: житель хорошо относится к игроку
world_trader_view-dislikes = Дороже: житель плохо относится к игроку
world_trader_view-left = Осталось: { $n }
world_trader_view-gone = Кончилось
    .tip = Кончилось: житель пополнит запас, когда поработает
world_trader_view-click = Щёлкни — посмотреть товары
world_trader_view-next = Что будет дальше
    .first = Каждый новый житель этой профессии берёт следующую строку. Переставь его рабочий блок, пока с жителем не торговали, — он возьмёт ещё одну.
    .more = Следующую строку возьмёт тот, кто первым дорастёт до этого уровня, потом следующий.
    .price = цена · после лечения
    .near = Ближе всех к этому
    .nobody = Пока некому: нет жителя этой профессии ниже уровнем.
    .xp = опыт { $n } из { $goal } · { $at }
world_trader_view-sells = { $name }, { $n }
world_trader_view-buys = покупает: { $name }
world_trader_view-cannot = Что именно выпадет, заранее не узнать.
