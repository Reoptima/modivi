# Texts of src/world/copies_all_view.rs: «Копии миров» of «Место на диске», unfolded, and the question before copies are
# deleted for good. "The newest" copy (самая новая) and "the last" one (последняя, единственная: no other is left) are two
# different things: do not use one word for both.

# The button of the row «Копии миров», and the link under «Можно освободить»: only opens the list, picks nothing.
copies_all_view-show = Pokaż kopie
copies_all_view-hide = Zwiń
# Under «Можно освободить». $size: "14,0 ГБ".
copies_all_view-also = Kolejne { $size } zajmują kopie światów.
copies_all_view-about = Z kopii można przywrócić świat, jeśli coś się z nim stanie. Zaznacz te, które nie są już potrzebne.
copies_all_view-none = Nie ma jeszcze kopii światów. Kopię można zrobić w oknie świata, na karcie „{ world-tab-copies }”.
copies_all_view-extra = Zaznacz wszystkie oprócz najnowszych
copies_all_view-delete = Usuń zaznaczone
# After a world's name. $size: all of them together.
copies_all_view-head = { $n ->
        [one] { $n } kopia
        [few] { $n } kopie
       *[many] { $n } kopii
    } · { $size }
# For a screen reader. $when: "Вчера, 21:40"; $world: the world's name.
copies_all_view-tick-world = Wszystkie kopie świata „{ $world }”
copies_all_view-tick-copy = Kopia świata „{ $world }”: { $when }
copies_all_view-folder-name = Pokaż plik kopii świata „{ $world }”: { $when }
copies_all_view-back-name = Przywróć świat „{ $world }” z kopii: { $when }
# Who made the copy, when it was the game itself.
copies_all_view-game = gra
# Marks of a copy.
copies_all_view-newest = najnowsza
copies_all_view-only = jedyna
copies_all_view-before = sprzed przejścia na { $mc }
    .tip = Tę kopię zrobiłem przed przejściem gry na { $mc }. Dzięki niej przejście można cofnąć razem ze światem.
copies_all_view-broken = uszkodzona
# Simple Backups: a full copy and the changes since, in files of their own.
copies_all_view-more = Pełna i { $n } { $n ->
        [one] uzupełnienie
        [few] uzupełnienia
       *[many] uzupełnień
    } do niej
copies_all_view-grows = Mod dopisuje do tej kopii nowe, dlatego można ją usunąć tylko razem ze wszystkimi wcześniejszymi kopiami tego moda.
copies_all_view-sealed = Mod dopisuje do tej kopii nowe, a obok leży jego kopia, której Modivi nie umie odczytać. Dlatego tej nie można usunąć.
copies_all_view-gone = Tych światów nie ma już w grze
copies_all_view-gone-text = Kopie to wszystko, co po nich zostało.
# $size: "3,1 ГБ".
copies_all_view-rest = Kolejne { $size } w tych folderach to nie kopie światów albo kopie, których Modivi nie umie odczytać. Ich nie rusza.

## The question before copies are deleted for good
copies_all_view-ask = Usunąć na zawsze { $n ->
        [one] { $n } kopię
        [few] { $n } kopie
       *[many] { $n } kopii
    } światów — { $size }?
copies_all_view-ask-one = Usunąć na zawsze kopię świata „{ $world }” — { $size }?
# All that is left of a world the game has no more. $n: how many copies go.
copies_all_view-ask-last = { $n ->
        [1] Usunąć na zawsze ostatnią kopię świata „{ $world }”?
       *[other] Usunąć na zawsze wszystkie kopie świata „{ $world }”?
    }
copies_all_view-ask-text = { $n ->
        [1] Sam świat się nie zmieni. Ale usuniętej kopii nie da się przywrócić: nie będzie jej w oknie „{ history-title }”.
       *[other] Same światy się nie zmienią. Ale usuniętych kopii nie da się przywrócić: nie będzie ich w oknie „{ history-title }”.
    }
copies_all_view-ask-only = Innych kopii tego świata nie ma. Jeśli coś się z nim stanie, nie będzie go z czego przywrócić.
copies_all_view-ask-gone = Tego świata nie ma już w grze
# $when: "3 марта, 19:12"; $size: of all the copies that go.
copies_all_view-ask-gone-text = { $n ->
        [1] Kopia: { $when } ({ $size }) to wszystko, co po nim zostało. Gdy ją usuniesz, nie będzie z czego przywrócić świata.
       *[other] Te kopie ({ $size }) to wszystko, co po nim zostało. Gdy je usuniesz, nie będzie z czego przywrócić świata.
    }
# The same among copies of other worlds. $names: the worlds, each in quotes; $n: how many.
copies_all_view-ask-gone-many = { $n ->
        [1] Świata { $names } nie ma już w grze. Bez kopii nie będzie go z czego przywrócić.
       *[other] Światów { $names } nie ma już w grze. Bez kopii nie będzie ich z czego przywrócić.
    }
# A copy made before the game moved to version $mc. $when: when it was made, "20 декабря, 14:20".
copies_all_view-ask-before = Kopia świata „{ $world }” ({ $when }) powstała przed przejściem na { $mc }. Bez niej można będzie przywrócić samą grę, ale nie ten świat.
# This mod does not look whether its copies are still on the disk.
copies_all_view-ask-ftb3 = FTB Backups 3 nadal będzie pokazywać usunięte kopie na swojej liście w grze, ale nie da się do nich wrócić.
# A line of a world, and under it what stays.
copies_all_view-ask-row = { $world }: { $n ->
        [one] { $n } kopia
        [few] { $n } kopie
       *[many] { $n } kopii
    }
copies_all_view-ask-newest = Zostanie najnowsza: { $days ->
        [0] dzisiaj, { $time }.
        [1] wczoraj, { $time }.
       *[other] { $when }.
    }
# The newest one goes too, an older one stays.
copies_all_view-ask-older = Najnowsza z tych, które zostaną: { $days ->
        [0] dzisiaj, { $time }.
        [1] wczoraj, { $time }.
       *[other] { $when }.
    }
copies_all_view-ask-nothing = Nie zostanie żadna kopia tego świata.
