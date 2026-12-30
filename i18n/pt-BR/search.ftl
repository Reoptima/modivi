# Texts of src/search.rs.

## The search window (Ctrl+K)

search-button = Buscar
    .tip = Encontre qualquer coisa: uma página, um mod ou uma configuração dele ({ $keys })
search-hint = O que você procura? Uma página, um mod ou uma configuração
search-start = Por exemplo: “lento”, “Sodium”, “neblina” ou “desfazer”.
search-nothing = Nada encontrado. Tente outra palavra — ou procure no Modrinth.
search-reading = Lendo as configurações dos mods…
search-layout = Parece que outro layout de teclado estava ativado. Procurando “{ $query }”.
search-group-places = Páginas e ações
search-group-items = Instalado
search-more = Mais { $n } — mostrar
search-modrinth = Procurar “{ $query }” no Modrinth
    .sub = Mods novos para o seu jogo
search-keys-pick = escolher
search-keys-open = abrir
search-keys-close = fechar
search-key-enter = Enter
search-key-esc = Esc
search-kind = { $kind ->
    [pack] Pacote de recursos
    [shader] Shader
    [datapack] Pacote de dados
    [plugin] Plugin
    [library] Biblioteca
   *[mod] Mod
}
search-off = desativado
search-on-value = sim
search-off-value = não

## Where each place is in the window: under its name

search-spot-menu = Menu
search-spot-settings = { main-nav-more } · { setup-title }
search-spot-share = { main-nav-more } · { sharing-title }

## The pages and actions, and other words someone may look for them by

search-go-home = Meu jogo: dá para jogar?
    .words = início principal verificação problemas erros consertar tudo pronto mundos posso jogar
search-go-mods = Meus mods
    .words = modpack lista instalados ativar desativar remover apagar bibliotecas ajudantes
search-go-updates = Atualizações
    .words = atualizar tudo versões novas desatualizados { pages-tab-mods } { pages-tab-packs } { pages-tab-shaders }
search-go-off = Mods desativados
    .words = desligados desativei não funcionam
search-go-packs = { pages-tab-packs }
    .words = texturas texture packs resource packs imagens sons
search-go-shaders = { pages-tab-shaders }
    .words = sombras luz gráficos bonito Iris Oculus
search-go-datapacks = { pages-tab-datapacks }
    .words = datapacks mundos
search-go-catalog = { main-nav-catalog }
    .words = mods novos catálogo baixar instalar adicionar Modrinth pacotes de recursos shaders
search-go-crashes = { main-nav-crashes }
    .words = fecha sozinho crash trava não abre não inicia erro quebrou
search-go-more = { main-nav-more }
    .words = outro resto menu
search-go-upgrade = { pages-tab-upgrade }
    .words = atualizar o jogo mudar de versão Minecraft
search-go-speed = { speed-title }
    .words = lag travando engasgando fps lento acelerar desempenho otimizar distância de renderização Sodium Lithium memória RAM
search-go-keys = { keys-title }
    .words = controles atalhos botões conflito mesma tecla duas ações trocar tecla
search-go-server = { more-server }
    .words = servidor multijogador entrar conectar consigo entrar mods do servidor
search-go-own-server = { own_server-title }
    .words = servidor próprio meu servidor pasta do servidor server.properties eula mods do servidor sincronizar sincronização Fabric Forge NeoForge Paper
search-go-share = { sharing-title }
    .words = dar enviar salvar arquivo mrpack imagem Wi-Fi exportar lista de mods
search-go-take = Pegar o modpack de alguém
    .words = receber importar abrir arquivo mrpack imagem Wi-Fi amigo
search-go-world = { world_share-title }
    .words = compartilhar mundo enviar mundo salvar mundo mapa amigo
search-go-history = { history-title }
    .words = histórico desfazer reverter voltar cópia de segurança backup o que mudou
search-go-cleaning = { space-title }
    .words = espaço em disco liberar limpar apagar antigo cópias registros relatórios cache
search-go-access = { access-title }
    .words = acessibilidade texto grande letra pequena difícil de ver contraste alto contraste narrador leitor de tela NVDA animação movimento notificações mensagens
search-go-settings = Configurações do Modivi
    .words = opções programa beta versões
search-go-memory = { setup-memory-title }
    .words = RAM gigas gigabytes sem memória alocar
search-go-language = Idioma
    .words = idioma da janela tradução português inglês
search-go-update = Versão e atualizações do Modivi
    .words = atualizar Modivi procurar atualizações versão número da versão qual versão beta nova
search-go-playful = { setup-playful }
    .words = animações animação movimento divertido vivo mola faíscas marcas desligar animações
search-go-festive = { setup-festive }
    .words = festas ano novo inverno neve natal tirar a neve desligar
search-go-card = { setup-card-title }
    .words = placa de vídeo gráfica gpu nvidia geforce rtx intel amd radeon 3d fluido bateria
search-go-parts = { setup-parts }
    .words = download baixar lento trava parado cai não baixa em partes
search-go-folder = { more-folder }
    .words = abrir pasta .minecraft explorador arquivos
search-go-tune = { settings-all-title }
    .words = configs config opções dos mods configurações dos shaders
search-go-tour = { setup-tour-title }
    .words = ajuda como usar dicas onde fica
search-go-play = Jogar
    .words = iniciar o jogo abrir launcher começar
search-go-check = Verificar de novo
    .words = verificar novamente atualizar checar mods
search-go-quiz = { quiz-title }
    .words = questionário escolher o que instalar começar a jogar com mods conjunto inicial Fabric NeoForge carregador mods para amigos shaders mapa
search-go-tips = { tour-tips }
    .words = dicas ajuda tutorial passeio grupos mais mundo mapa
search-go-news = { tour-news }
    .words = novidades artigo o que há de novo recursos imagens versão sobre o programa
search-go-support = { support-title }
    .words = apoiar ajudar estrela github link divulgar doar doação ko-fi kofi patreon ideia sugerir opinião
search-go-game = Escolher jogo
    .words = versão do jogo instalação launcher Prism Modrinth App CurseForge ATLauncher

search-go-ai = { mcp-title }
    .words = IA inteligência artificial claude chatgpt codex mcp conectar
search-go-wait = { setup-wait-title }
    .words = esperar espera segundos timer contagem apagar na hora botão não esperar

search-at-tip = Digite @ e o nome de um mod para buscar só nele.
search-no-mod = Nenhum mod instalado se chama “{ $name }”.
search-mod-nothing = Nada encontrado neste mod. Tente outra palavra.
