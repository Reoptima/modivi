# Texts of src/world/spawn_view.rs: the layer «Где могут появиться монстры» in the layers' panel and under the pointer in 3D.

## The layers' panel
spawn_view-layer = Gdzie mogą pojawić się potwory
    .tip = Miejsca, gdzie gra może stworzyć potwora: odpowiednia podłoga, dwa bloki wysokości i ciemność. Światło jest takie jak przy ostatnim zapisie świata.
spawn_view-always = Zawsze: jest tam ciemno nawet w dzień
spawn_view-night = Tylko nocą i w czasie burzy
    .tip = Na powierzchni to prawie cały teren. Odznacz, a zostaną jaskinie i ciemne kąty.
spawn_view-nether = Tu zmieści się potwór
spawn_view-end = Tu może pojawić się enderman
spawn_view-nether-words = W Netherze światło prawie nie przeszkadza. Zzombifikowane pigliny, ghasty, kostki magmy, pigliny i hogliny pojawiają się także przy lawie i pochodniach. Szkielety, witherowe szkielety i endermany tylko tam, gdzie światło bloków nie przekracza 7.
spawn_view-unknown-dim = Modivi nie zna zasad tego wymiaru: pokazano jak na Nadziemiu.
spawn_view-peaceful = W tym świecie potwory teraz się nie pojawiają: poziom trudności Pokojowy. Zaznaczono, gdzie by się pojawiły.
spawn_view-off = W tym świecie potwory teraz się nie pojawiają: tak ustalono w zasadach gry. Zaznaczono, gdzie by się pojawiły.
spawn_view-old = Świat ze starej wersji gry: wtedy potwory pojawiały się też przy słabym świetle bloków, do 7.
spawn_view-saved-minutes = { $n ->
        [0] Światło jak przy zapisie świata przed chwilą
        [one] Światło jak przy zapisie świata { $n } minutę temu
        [few] Światło jak przy zapisie świata { $n } minuty temu
       *[many] Światło jak przy zapisie świata { $n } minut temu
    }
spawn_view-saved-hours = { $n ->
        [one] Światło jak przy zapisie świata { $n } godzinę temu
        [few] Światło jak przy zapisie świata { $n } godziny temu
       *[many] Światło jak przy zapisie świata { $n } godzin temu
    }
spawn_view-saved-days = { $n ->
        [one] Światło jak przy zapisie świata { $n } dzień temu
       *[other] Światło jak przy zapisie świata { $n } dni temu
    }
spawn_view-game-open = Gra jest otwarta: zapisuje świat co 5 minut.
    .server = Serwer jest uruchomiony: zapisuje świat co 5 minut.
spawn_view-unlit = { $n ->
        [one] Światło nie jest policzone w { $n } [chunku](term-chunk): nic tam nie zaznaczono. Gra je policzy, gdy ktoś się zbliży.
       *[other] Światło nie jest policzone w { $n } [chunkach](term-chunk): nic tam nie zaznaczono. Gra je policzy, gdy ktoś się zbliży.
    }
spawn_view-why = [Dlaczego tu nie zaznaczono](term-no-spawn)

## Under the pointer in 3D
spawn_view-here-always = Potwory: zawsze
spawn_view-here-night = Potwory: tylko nocą
spawn_view-here-nether = { spawn_view-nether }
spawn_view-here-end = { spawn_view-end }
spawn_view-closer = Przybliż mapę, aby zobaczyć warstwę.
spawn_view-fair-cut = W uczciwej grze warstwa jest widoczna tylko bez przekroju: przekrój pokazałby jaskinie, w których gracze jeszcze nie byli.
