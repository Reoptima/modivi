# Texts of src/world/copies_all_view.rs: «Копии миров» of «Место на диске», unfolded, and the question before copies are
# deleted for good. "The newest" copy (самая новая) and "the last" one (последняя, единственная: no other is left) are two
# different things: do not use one word for both.

# The button of the row «Копии миров», and the link under «Можно освободить»: only opens the list, picks nothing.
copies_all_view-show = Montrer les copies
copies_all_view-hide = Replier
# Under «Можно освободить». $size: "14,0 ГБ".
copies_all_view-also = Les copies des mondes prennent encore { $size }.
copies_all_view-about = Une copie permet de récupérer un monde s'il lui arrive quelque chose. Coche celles dont tu n'as plus besoin.
copies_all_view-none = Il n'y a pas encore de copies de mondes. Tu peux en faire une dans la fenêtre d'un monde, onglet « { world-tab-copies } ».
copies_all_view-extra = Tout sélectionner sauf les plus récentes
copies_all_view-delete = Supprimer la sélection
# After a world's name. $size: all of them together.
copies_all_view-head = { $n ->
        [one] { $n } copie
       *[other] { $n } copies
    } · { $size }
# For a screen reader. $when: "Вчера, 21:40"; $world: the world's name.
copies_all_view-tick-world = Toutes les copies du monde « { $world } »
copies_all_view-tick-copy = Copie du monde « { $world } » : { $when }
copies_all_view-folder-name = Montrer le fichier de la copie du monde « { $world } » : { $when }
copies_all_view-back-name = Restaurer le monde « { $world } » à partir de la copie : { $when }
# Who made the copy, when it was the game itself.
copies_all_view-game = jeu
# Marks of a copy.
copies_all_view-newest = la plus récente
copies_all_view-only = la seule
copies_all_view-before = avant le passage à { $mc }
    .tip = J'ai fait cette copie avant le passage du jeu à { $mc }. Avec elle, on peut annuler le passage et retrouver le monde tel qu'il était.
copies_all_view-broken = abîmée
# Simple Backups: a full copy and the changes since, in files of their own.
copies_all_view-more = Copie complète et { $n ->
        [one] { $n } ajout
       *[other] { $n } ajouts
    }
copies_all_view-grows = Le mod ajoute les nouvelles copies à celle-ci : on ne peut la supprimer qu'avec toutes les copies précédentes de ce mod.
copies_all_view-sealed = Le mod ajoute les nouvelles copies à celle-ci, et à côté se trouve une copie de ce mod que Modivi ne sait pas lire. On ne peut donc pas la supprimer.
copies_all_view-gone = Ces mondes ne sont plus dans le jeu
copies_all_view-gone-text = Les copies sont tout ce qu'il en reste.
# $size: "3,1 ГБ".
copies_all_view-rest = Encore { $size } dans ces dossiers ne sont pas des copies de mondes, ou sont des copies que Modivi ne sait pas lire. Il n'y touche pas.

## The question before copies are deleted for good
copies_all_view-ask = Supprimer pour de bon { $n ->
        [one] { $n } copie
       *[other] { $n } copies
    } de mondes – { $size } ?
copies_all_view-ask-one = Supprimer pour de bon la copie du monde « { $world } » – { $size } ?
# All that is left of a world the game has no more. $n: how many copies go.
copies_all_view-ask-last = { $n ->
        [1] Supprimer pour de bon la dernière copie du monde « { $world } » ?
       *[other] Supprimer pour de bon toutes les copies du monde « { $world } » ?
    }
copies_all_view-ask-text = { $n ->
        [1] Le monde lui-même ne changera pas. Mais une copie supprimée ne se récupère pas : elle ne sera pas dans « { history-title } ».
       *[other] Les mondes eux-mêmes ne changeront pas. Mais des copies supprimées ne se récupèrent pas : elles ne seront pas dans « { history-title } ».
    }
copies_all_view-ask-only = Il n'y a pas d'autre copie de ce monde. S'il lui arrive quelque chose, il n'y aura plus de copie pour le récupérer.
copies_all_view-ask-gone = Ce monde n'est plus dans le jeu
# $when: "3 марта, 19:12"; $size: of all the copies that go.
copies_all_view-ask-gone-text = { $n ->
        [1] La copie du { $when } ({ $size }) est tout ce qu'il en reste. Une fois supprimée, il n'y aura plus rien pour récupérer le monde.
       *[other] Ces copies ({ $size }) sont tout ce qu'il en reste. Une fois supprimées, il n'y aura plus rien pour récupérer le monde.
    }
# The same among copies of other worlds. $names: the worlds, each in quotes; $n: how many.
copies_all_view-ask-gone-many = { $n ->
        [1] Le monde { $names } n'est plus dans le jeu. Sans ses copies, il n'y aura plus rien pour le récupérer.
       *[other] Les mondes { $names } ne sont plus dans le jeu. Sans leurs copies, il n'y aura plus rien pour les récupérer.
    }
# A copy made before the game moved to version $mc. $when: when it was made, "20 декабря, 14:20".
copies_all_view-ask-before = La copie du monde « { $world } » ({ $when }) date d'avant le passage à { $mc }. Sans elle, on pourra récupérer le jeu lui-même, mais pas ce monde.
# This mod does not look whether its copies are still on the disk.
copies_all_view-ask-ftb3 = FTB Backups 3 continuera d'afficher les copies supprimées dans sa liste en jeu, mais on ne pourra plus y revenir.
# A line of a world, and under it what stays.
copies_all_view-ask-row = { $world } : { $n ->
        [one] { $n } copie
       *[other] { $n } copies
    }
copies_all_view-ask-newest = La plus récente reste : { $days ->
        [0] aujourd'hui, { $time }.
        [1] hier, { $time }.
       *[other] { $when }.
    }
# The newest one goes too, an older one stays.
copies_all_view-ask-older = La plus récente de celles qui restent : { $days ->
        [0] aujourd'hui, { $time }.
        [1] hier, { $time }.
       *[other] { $when }.
    }
copies_all_view-ask-nothing = Il ne restera aucune copie de ce monde.
