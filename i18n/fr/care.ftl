# Texts of src/care.rs: a .jar dropped onto the window, pinned versions, mods that do not work together, abandoned mods.

## A pinned version
care-pin = Garder cette version
care-pin-tip = Alors « Tout mettre à jour » ne touchera pas ce fichier, et il n'aura pas de marque de mise à jour. Tu peux toujours le mettre à jour toi-même.
care-pin-on = Version gardée : « Tout mettre à jour » n'y touche pas.
care-pin-held = La version { $version } est sortie, mais le fichier est gardé tel quel, donc il ne se mettra pas à jour tout seul.
care-pin-update = Mettre à jour quand même
care-pin-update-tip = Il restera gardé, sur la nouvelle version.
care-pin-mark = Version gardée : « Tout mettre à jour » n'y touche pas
care-pin-mark-held = Version gardée. Nouvelle version : { $version }

## Mods that do not work together, from the list inside Modivi
care-known-renderer = « { $a } » et « { $b } » ne marchent pas ensemble : les deux changent la façon dont le jeu dessine le monde. Le jeu risque de ne pas démarrer ou de planter.
care-known-shaders = « { $a } » et « { $b } » ne marchent pas ensemble : les deux ajoutent des shaders et se gênent. Le jeu risque de ne pas démarrer ou de planter.
care-known-replaced = « { $b } » fait déjà tout ce que faisait « { $a } », et ensemble ils se gênent.
care-known-fix = Désactiver « { $name } »

## Abandoned mods
care-stale = « { $name } » n'a pas été mis à jour depuis longtemps : la dernière fois, c'était il y a plus { $years ->
        [1] d'un an
       *[other] de { $years } ans
    }, et Modrinth n'en a pas de version pour { $mc }. Tant qu'il marche, tout va bien.
care-archived = Ses auteurs ne développent plus « { $name } » : sur Modrinth, il est archivé. Tant qu'il marche, tout va bien.
care-stale-home = { care-stale } Des mods semblables sont sur sa page.
care-archived-home = { care-archived } Des mods semblables sont sur sa page.
care-similar = Mods semblables
care-similar-wait = Je cherche des mods semblables…
care-similar-none = Aucun mod semblable pour ton jeu.
care-similar-error = La recherche de mods semblables n'a pas marché : { $error }
care-similar-tip = Ouvrir la page de ce mod
care-similar-line = { $author } · { $count } { $n ->
        [one] téléchargement
       *[other] téléchargements
    } · { $about }
