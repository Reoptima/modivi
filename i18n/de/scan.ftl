scan-profile-plain = { $mc } – ohne Mods

scan-profile = { $mc } – { $loader } { $version }

scan-loader-none = Spiel ohne Mods

scan-file-not-pack = das ist kein Paket

scan-file-broken = die Datei ist beschädigt
# Temporary read failure during a scan, also shown when sharing.
scan-unread = { $file } konnte nicht gelesen werden. Prüfe gleich noch einmal.
scan-unread-short = Datei noch nicht lesbar

scan-file-not-resourcepack = das ist kein Ressourcenpaket (vielleicht ein Archiv, in dem Pakete liegen)

scan-file-not-shader = das ist kein Shader

scan-file-not-datapack = das ist kein Datenpaket
# A plugin of a Paper or Spigot server put among the mods.
scan-plugin-not-mod = das ist ein Plugin für Paper- und Spigot-Server, kein Mod

scan-folder-mods = Mods

scan-folder-packs = Ressourcenpakete

scan-folder-shaders = Shader

scan-folder-datapacks = Datenpakete
scan-folder-plugins = Plugins

scan-folder-world = Datenpakete der Welt „{ $world }“

scan-fix-remove = Entfernen

scan-fix-remove-old = Alte entfernen

scan-fix-remove-name = „{ $name }“ entfernen

scan-fix-update = „{ $name }“ aktualisieren

scan-fix-loader = { $loader } auf { $version } aktualisieren

scan-fix-download = „{ $name }“ herunterladen

scan-fix-replace = Durch { $version } ersetzen

scan-library-off = Deine Mods brauchen „{ $name }“. Dieser Mod ist ausgeschaltet.
scan-library-choice = Für „{ $mod }“ konnte kein Mod ausgewählt werden. Prüfe die ausgeschalteten Mods in der Liste.
scan-enable-changed = Der Mod konnte nicht eingeschaltet werden. Prüfe das Spiel und die Dateien erneut.
scan-fix-enable = „{ $name }“ einschalten
scan-fix-off = „{ $name }“ ausschalten
scan-fix-keep-on = Eingeschaltet lassen

scan-fix-config-back = Wiederherstellen

scan-fix-config-reset = Einstellungen zurücksetzen

scan-loader-new = Es gibt eine neue Version von { $loader }: { $version } (du hast { $have }). Du musst nicht aktualisieren, aber manche neuen Mods brauchen sie.
# The same, for a version whose name is not its installer's: made by hand, it may have arguments and libraries of its own.
scan-loader-new-own = Es gibt eine neue Version von { $loader }: { $version } (du hast { $have }). Diese Spielversion wurde anscheinend von Hand eingerichtet. Modivi ändert sie nicht, damit nichts verloren geht, was hinzugefügt wurde: Der Installer von der Website legt eine neue Version daneben an, ohne diese Ergänzungen. Du musst nicht aktualisieren, aber manche neuen Mods brauchen sie.

scan-loader-new-other = Es gibt eine neue Version von { $loader }: { $version } (du hast { $have }). Eingebaut wird sie vom Programm { $launcher }: Du kannst sie in den Einstellungen der Instanz aktualisieren. Du musst nicht aktualisieren, aber manche neuen Mods brauchen sie.
scan-loader-new-server = Es gibt eine neue Version von { $loader }: { $version } (der Server hat { $have }). Du kannst sie mit demselben Installer aktualisieren, mit dem der Server eingerichtet wurde. Du musst nicht aktualisieren, aber manche neuen Mods brauchen sie.

scan-stray = Im Ordner „{ $folder }“ liegt „{ $file }“ – solche Dateien sieht das Spiel nicht. Wahrscheinlich ist sie dort überflüssig.
scan-nested = Im Ordner „{ $folder }“ in „{ $mods }“ { $n ->
        [one] liegt { $n } Mod
       *[other] liegen { $n } Mods
    } – das Spiel lädt keine Mods aus Ordnern in „{ $mods }“.

scan-config-broken = Die Einstellungen von „{ $name }“ sind kaputt (Datei „{ $file }“, Zeile { $line }). Deshalb startet das Spiel vielleicht nicht.

scan-config-broken-file = Die Einstellungsdatei „{ $file }“ ist kaputt (Zeile { $line }). Deshalb startet das Spiel vielleicht nicht.

scan-twice = „{ $name }“ ist zweimal installiert. Das Spiel nimmt nur eine Kopie – die alte entfernst du am besten.

scan-not-a-mod = „{ $file }“ sieht nicht wie ein Mod aus – das Spiel lädt ihn nicht.

scan-not-a-mod-why = „{ $file }“ sieht nicht wie ein Mod aus – das Spiel lädt ihn nicht ({ $why }).

scan-wrong-loader = „{ $name }“ ist für { $wants } gemacht. In der gewählten Spielversion mit { $have } funktioniert er nicht.
# Multiple loaders and no reliable last launch.
scan-choose-game = Wähle oben im Fenster eine Spielversion aus, um deine Mods zu prüfen. Modivi konnte die zuletzt gespielte Version nicht ermitteln.

scan-server-only = „{ $name }“ ist nur für Server – im normalen Spiel tut er nichts.
scan-client-only = „{ $name }“ läuft nur clientseitig. Auf einem Server wird die Datei nicht gebraucht und kann verhindern, dass der Server startet.
scan-client-skipped = „{ $name }“ läuft nur clientseitig: Der Server lädt die Datei nicht. Sie stört nicht, wird hier aber nicht gebraucht und kann weg.

scan-dep-missing = Für „{ $name }“ braucht es noch einen Mod – „{ $mod }“{ $count ->
        [0] {""}
       *[other] {" "}(Version { $rule })
    }, aber der fehlt.{ $search ->
        [failed] {" "}Ich konnte ihn auf Modrinth nicht finden – such ihn selbst nach dem Namen.
        [unfit] {" "}Eine passende Version für dein Spiel gibt es auf Modrinth nicht.
       *[other] {""}
    }

scan-wrong-game = „{ $name }“ ist für eine andere Spielversion gemacht (nötig ist { $rule }, du hast { $have }).

scan-dep-version = Für „{ $name }“ braucht es eine andere Version von „{ $dep }“: nötig ist { $rule }, installiert ist { $have }.{ $installer ->
        [yes] {" "}Aktualisiere { $dep } mit seinem Installationsprogramm.
       *[no] {""}
    }
# One version of $mod can be put in for the mods that need it, and it does not suit $name. $rule: the versions $name takes;
# $other: the version the others take.
scan-dep-apart = „{ $name }“ funktioniert nur mit einer anderen Version von „{ $mod }“: Er braucht { $rule }, zu den anderen Mods passt { $other }. Zusammen mit ihnen startet er nicht.
scan-dep-optional = „{ $name }“ funktioniert nicht mit jeder Version von „{ $dep }“: Passend ist { $rule }, installiert ist { $have }. Mit beiden zusammen startet das Spiel nicht.

scan-rule-or = {" "}oder{" "}

scan-breaks = „{ $name }“ und „{ $other }“ funktionieren nicht zusammen – so schreibt es der Entwickler. Behalte nur einen von beiden.

scan-conflicts = „{ $name }“ und „{ $other }“ funktionieren vielleicht nicht gut zusammen – so schreibt es der Entwickler.

scan-incompatible = „{ $name }“ und „{ $other }“ funktionieren nicht zusammen (so steht es auf Modrinth). Behalte nur einen von beiden.
# The code of one mod calls what the other has not got in this version: the one that is to be put in; or the one that is here, when only a newer one has it. $name, $version: the mod that calls; $other, $new: the other and that version of it. $sure: 1 it does not start without it, 0 it can do without that mod.
scan-gone = { $sure ->
    [1] „{ $name }“ { $version } verwendet Teile von „{ $other }“, die es in Version { $new } nicht gibt.
   *[0] „{ $name }“ { $version } verwendet Teile von „{ $other }“, die es in Version { $new } nicht gibt, und funktioniert dann vielleicht nicht richtig.
}

scan-unused-library = „{ $name }“ ist eine Bibliothek für andere Mods, aber im Moment braucht sie keiner. Du kannst sie entfernen.

scan-bad-file = Im Ordner „{ $folder }“ liegt „{ $file }“: { $problem }.

scan-datapack-format = Das Datenpaket „{ $name }“ in der Welt „{ $world }“ ist für eine andere Spielversion gemacht – es funktioniert vielleicht nicht (Format { $lo }–{ $hi }, nötig ist { $want }).

scan-pack-format = { $state ->
        [on] Für das Spiel ist das Ressourcenpaket „{ $name }“ für eine andere Version gemacht, deshalb schaltet es das Paket beim Start aus. Du kannst es eingeschaltet lassen, aber manche Bilder sehen dann vielleicht falsch aus
       *[off] Das Ressourcenpaket „{ $name }“ ist für eine andere Spielversion gemacht – manche Bilder sehen vielleicht falsch aus
    }{ $told ->
        [no] {""}
       *[yes] {" "}(Format { $lo }–{ $hi }, nötig ist { $want })
    }.

scan-pack-missing = Das Ressourcenpaket „{ $name }“ ist im Spiel eingeschaltet, aber seine Datei fehlt. Beim Start nimmt das Spiel es selbst aus der Liste.

scan-project-gone = Der Mod „{ $name }“ ist ganz von Modrinth verschwunden, obwohl er früher dort war. Das passiert, wenn in einem Mod ein Virus gefunden wird – oder der Entwickler ihn einfach gelöscht hat. Entferne ihn lieber, bis du weißt, was los ist.

scan-version-gone = Deine Version des Mods „{ $name }“ wurde von Modrinth entfernt. Meistens werden so alte Versionen entfernt, manchmal aber auch Versionen mit Viren. Installiere lieber eine andere.

scan-unknown-origin = Ich weiß nicht, woher der Mod „{ $name }“ kommt: Auf Modrinth gibt es so eine Datei nicht. Hast du ihn selbst heruntergeladen – von CurseForge, GitHub oder der Seite des Entwicklers? Dann ist alles in Ordnung. Wenn du nicht weißt, woher er ist, entferne ihn lieber.

scan-world-lacking = In { $place } wurde mit dem Mod „{ $name }“ gespielt, aber { $state ->
        [off] er ist gerade ausgeschaltet
       *[missing] er fehlt gerade
    }. Wenn du ohne ihn dort hineingehst, ist alles, was von ihm stammt, für immer weg.

scan-overlap = „{ $pack }“ ersetzt { $n } { $n ->
        [one] Bild
       *[other] Bilder
    } aus „{ $other }“. Das ist normal – so funktionieren Pakete.

scan-keep-fits = diese Version passt auch zur neuen

scan-keep-likely = startet wahrscheinlich auch so

scan-keep-unknown = er ist nicht auf Modrinth – schau auf der Seite des Entwicklers nach
