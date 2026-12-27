# Texts of src/world/copies_all_view.rs: «Копии миров» of «Место на диске», unfolded, and the question before copies are
# deleted for good. "The newest" copy (самая новая) and "the last" one (последняя, единственная: no other is left) are two
# different things: do not use one word for both.

# The button of the row «Копии миров», and the link under «Можно освободить»: only opens the list, picks nothing.
copies_all_view-show = Kopien zeigen
copies_all_view-hide = Einklappen
# Under «Можно освободить». $size: "14,0 ГБ".
copies_all_view-also = Weitere { $size } belegen Kopien von Welten.
copies_all_view-about = Aus einer Kopie lässt sich eine Welt zurückholen, wenn mit ihr etwas passiert. Hake die an, die du nicht mehr brauchst.
copies_all_view-none = Noch gibt es keine Kopien von Welten. Eine Kopie machst du im Fenster der Welt unter „{ world-tab-copies }“.
copies_all_view-extra = Alle außer den neuesten auswählen
copies_all_view-delete = Ausgewählte löschen
# After a world's name. $size: all of them together.
copies_all_view-head = { $n ->
        [one] { $n } Kopie
       *[other] { $n } Kopien
    } · { $size }
# For a screen reader. $when: "Вчера, 21:40"; $world: the world's name.
copies_all_view-tick-world = Alle Kopien der Welt „{ $world }“
copies_all_view-tick-copy = Kopie der Welt „{ $world }“: { $when }
copies_all_view-folder-name = Datei der Kopie von „{ $world }“ zeigen: { $when }
copies_all_view-back-name = Welt „{ $world }“ aus der Kopie zurückholen: { $when }
# Who made the copy, when it was the game itself.
copies_all_view-game = Spiel
# Marks of a copy.
copies_all_view-newest = die neueste
copies_all_view-only = die einzige
copies_all_view-before = vor dem Wechsel zu { $mc }
    .tip = Diese Kopie habe ich vor dem Wechsel des Spiels zu { $mc } gemacht. Mit ihr lässt sich der Wechsel zusammen mit der Welt rückgängig machen.
copies_all_view-broken = beschädigt
# Simple Backups: a full copy and the changes since, in files of their own.
copies_all_view-more = Volle Kopie und { $n ->
        [one] { $n } Ergänzung
       *[other] { $n } Ergänzungen
    } dazu
copies_all_view-grows = Der Mod hängt neue Kopien an diese an. Deshalb lässt sie sich nur zusammen mit allen früheren Kopien dieses Mods löschen.
copies_all_view-sealed = Der Mod hängt neue Kopien an diese an, und daneben liegt eine Kopie dieses Mods, die Modivi nicht lesen kann. Deshalb lässt sich diese nicht löschen.
copies_all_view-gone = Diese Welten sind nicht mehr im Spiel
copies_all_view-gone-text = Die Kopien sind alles, was von ihnen übrig ist.
# $size: "3,1 ГБ".
copies_all_view-rest = Weitere { $size } in diesen Ordnern sind keine Kopien von Welten oder Kopien, die Modivi nicht lesen kann. Die rührt er nicht an.

## The question before copies are deleted for good
copies_all_view-ask = { $n ->
        [one] { $n } Kopie
       *[other] { $n } Kopien
    } von Welten endgültig löschen – { $size }?
copies_all_view-ask-one = Kopie der Welt „{ $world }“ endgültig löschen – { $size }?
# All that is left of a world the game has no more. $n: how many copies go.
copies_all_view-ask-last = { $n ->
        [1] Die letzte Kopie der Welt „{ $world }“ endgültig löschen?
       *[other] Alle Kopien der Welt „{ $world }“ endgültig löschen?
    }
copies_all_view-ask-text = { $n ->
        [1] Die Welt selbst ändert sich nicht. Aber eine gelöschte Kopie lässt sich nicht zurückholen: Unter „{ history-title }“ steht sie nicht.
       *[other] Die Welten selbst ändern sich nicht. Aber gelöschte Kopien lassen sich nicht zurückholen: Unter „{ history-title }“ stehen sie nicht.
    }
copies_all_view-ask-only = Andere Kopien dieser Welt gibt es nicht. Wenn mit ihr etwas passiert, lässt sie sich aus nichts mehr zurückholen.
copies_all_view-ask-gone = Diese Welt ist nicht mehr im Spiel
# $when: "3 марта, 19:12"; $size: of all the copies that go.
copies_all_view-ask-gone-text = { $n ->
        [1] Die Kopie vom { $when } ({ $size }) ist alles, was von ihr übrig ist. Ist sie gelöscht, lässt sich die Welt nicht mehr zurückholen.
       *[other] Diese Kopien ({ $size }) sind alles, was von ihr übrig ist. Sind sie gelöscht, lässt sich die Welt nicht mehr zurückholen.
    }
# The same among copies of other worlds. $names: the worlds, each in quotes; $n: how many.
copies_all_view-ask-gone-many = { $n ->
        [1] Die Welt { $names } ist nicht mehr im Spiel. Ohne ihre Kopien lässt sie sich nicht mehr zurückholen.
       *[other] Die Welten { $names } sind nicht mehr im Spiel. Ohne ihre Kopien lassen sie sich nicht mehr zurückholen.
    }
# A copy made before the game moved to version $mc. $when: when it was made, "20 декабря, 14:20".
copies_all_view-ask-before = Die Kopie der Welt „{ $world }“ ({ $when }) stammt aus der Zeit vor dem Wechsel zu { $mc }. Ohne sie lässt sich noch das Spiel selbst zurückholen, aber nicht diese Welt.
# This mod does not look whether its copies are still on the disk.
copies_all_view-ask-ftb3 = FTB Backups 3 zeigt die gelöschten Kopien weiter in seiner Liste im Spiel, aber zu ihnen zurückkehren kann man nicht mehr.
# A line of a world, and under it what stays.
copies_all_view-ask-row = { $world }: { $n ->
        [one] { $n } Kopie
       *[other] { $n } Kopien
    }
copies_all_view-ask-newest = Die neueste bleibt: { $days ->
        [0] heute, { $time }.
        [1] gestern, { $time }.
       *[other] { $when }.
    }
# The newest one goes too, an older one stays.
copies_all_view-ask-older = Die neueste von denen, die bleiben: { $days ->
        [0] heute, { $time }.
        [1] gestern, { $time }.
       *[other] { $when }.
    }
copies_all_view-ask-nothing = Von dieser Welt bleibt keine Kopie.
