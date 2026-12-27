# Texts of src/access: «Специальные возможности» — the section in «Ещё», and the welcome shown once when the
# system has some of it on. Features are named by what they do, never by groups of people.

# The section's name, as Minecraft and Windows have it: the page, its card in «Ещё», the welcome, the search.
access-title = Acessibilidade
access-about = Como o Modivi mostra texto, cores e movimento. “{ common-as-system }” segue as configurações do computador.

## The choices of a part ({ common-as-system } comes first)
access-on = Ligado
access-off = Desligado
# «Меньше движения»: always less motion, or never.
access-always = Sempre
access-never = Nunca

## The parts of the section
access-contrast = Modo de alto contraste
    .text = Cores nítidas: texto, bordas e ícones ficam mais fáceis de ver.
# Under a part's choices, when the system has it on now.
access-contrast-system = O alto contraste está ativado no sistema agora.
access-text = Tamanho do texto
    .text = Tudo na janela fica maior: texto, botões, ícones.
    .keys = As teclas também mudam: { $key } com mais ou menos; { $key } e 0 voltam ao tamanho do sistema.
# $n: the system's text size in per cent.
access-text-system = O texto do sistema está maior que o normal: { $n }%.
access-calm = Reduzir movimento
    .text = Janelas e listas aparecem na hora, sem movimentos suaves.
access-calm-system = Os efeitos de animação estão desativados no sistema agora.
access-calm-playful = Também desativa as animações divertidas de “{ setup-title }”.
access-messages = Mensagens
    .text = Embaixo da janela aparece uma mensagem com o que foi feito e o botão “{ windows-undo }”.
access-stay = Mensagens não somem sozinhas
    .tip = A mensagem fica até você apertar “{ windows-toast-hide }”.
# A tick: the messages stay as long as the system's notifications, which stay longer. $n: seconds.
access-notices = Mostrar pelo mesmo tempo que as notificações do sistema: { $n } { $n ->
        [one] segundo
       *[other] segundos
    }
access-reader = Leitores de tela
access-reader-windows = O Modivi funciona com leitores de tela: NVDA, JAWS, Narrador.
access-reader-mac = O Modivi funciona com o leitor de tela VoiceOver.
access-reader-linux = O Modivi funciona com o leitor de tela Orca.
access-reader-on = Um leitor de tela está rodando agora.

## The welcome, shown once when the system has something of it on
access-welcome-lead = Ligado no sistema:
# The tick under each thing the system has on.
access-welcome-use = Usar no Modivi
# For a screen reader: the same tick, with what it is about.
access-welcome-use-for = Usar no Modivi: { $what }
# $n: the system's text size in per cent.
access-welcome-text = { access-text }: { $n }%
# $n: seconds.
access-welcome-notices = Notificações ficam mais tempo: { $n } { $n ->
        [one] segundo
       *[other] segundos
    }
    .text = As mensagens do Modivi também vão ficar mais tempo.
access-welcome-reader = Um leitor de tela está rodando
access-welcome-later = Dá para mudar tudo isso depois: “{ main-nav-more }” → “{ access-title }”
access-welcome-go = Continuar
