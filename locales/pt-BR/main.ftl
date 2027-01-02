# SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
#
# SPDX-License-Identifier: GPL-3.0-or-later

app-title = eSports Manager
app-version = Versão { $version }
app-loading = Carregando
app-failed = O jogo não conseguiu abrir esta tela.
language-label = Idioma

theme-label = Tema
theme-help = Sistema segue o seu aparelho.
theme-system = Sistema
theme-light = Claro
theme-dark = Escuro
theme-to-light = Usar cores claras
theme-to-dark = Usar cores escuras

# Como o jogador se sente na equipe, do melhor para o pior
morale-very-high = Muito alta
morale-high = Alta
morale-okay = Normal
morale-low = Baixa
morale-very-low = Muito baixa

# Como o jogador vem jogando, do melhor para o pior
form-hot = Excelente
form-good = Boa
form-steady = Estável
form-poor = Ruim
form-cold = Péssima

# How a player did in one match, from worst to best
performance-terrible = Péssima
performance-bad = Ruim
performance-good = Boa
performance-awesome = Incrível
performance-excellent = Excelente
performance-perfect = Perfeita

# How a match ended for a team. The letter fits in a small square.
result-won = Vitória
result-won-letter = V
result-drawn = Empate
result-drawn-letter = E
result-lost = Derrota
result-lost-letter = D
# $results is a list such as "Vitória, Derrota, Vitória"
last-matches = Últimas partidas, a mais recente no fim: { $results }

# Ao lado de um interruptor
switch-on = Ligado
switch-off = Desligado

# Um número com um botão de cada lado
number-less = Diminuir { $label }
number-more = Aumentar { $label }
number-wrong = Escreva um número inteiro de { $least } a { $most }.

# Embaixo de uma busca que não achou nada
search-none-help = Confira a escrita ou limpe a busca.

# People, and the states of a list
player-morale = Moral
player-ovr = OVR
ovr-look = Cores do OVR
ovr-look-help = Onde você vê o quanto um jogador é bom.
ovr-look-numbers = Números coloridos
ovr-look-tiles = Blocos coloridos
view-label = Mostrar como
view-list = Lista
view-cards = Cards
state-retry = Tentar de novo

# O que o `esm validate` diz.
world-package = { $title } { $version }
world-authors = Autoria: { $authors }
world-licence = Licença: { $licence }
world-size =
    { $teams ->
        [one] { $teams } time
       *[other] { $teams } times
    }, { $players ->
        [one] { $players } jogador
       *[other] { $players } jogadores
    }, { $tournaments ->
        [one] { $tournaments } campeonato
       *[other] { $tournaments } campeonatos
    }
world-good = Nenhum problema encontrado.
world-problems =
    { $count ->
        [one] { $count } problema encontrado.
       *[other] { $count } problemas encontrados.
    }

# O que há de errado em um arquivo de um pacote. O arquivo, a linha e o campo vêm antes.
problem-unreadable = O jogo não consegue ler isto. Confira se existe e se é um arquivo de texto.
problem-not-ron = O jogo não lê arquivos como este. Um pacote tem arquivos .ron e imagens (.svg, .png, .jpg, .jpeg ou .webp), e pode ter um README.md e um LICENSE.
problem-no-manifest = Esta pasta não tem manifest.ron, então não é um pacote.
problem-unknown-format = Este pacote usa o formato { $found }, que esta versão do jogo não consegue ler.
problem-repeated-package = { $id } aparece duas vezes neste mundo.
problem-missing-package = Este pacote precisa que { $id } venha antes dele.
problem-old-package = Este pacote precisa de { $id } { $needed } ou mais novo, e este mundo tem { $found }.
problem-same-id = { $id } já está em { $first }. Um id só pode aparecer uma vez em um pacote.
problem-comma = Falta uma vírgula antes disto.
problem-quote = Este texto não tem aspas no final.
problem-extra-text = Há alguma coisa depois do final.
problem-grammar = Isto não é RON válido.
problem-number = Escreva um número inteiro aqui, sem aspas.
problem-text = Escreva um texto aqui, entre aspas.
problem-list = Escreva uma lista aqui, entre [ e ].
problem-map = Escreva chaves e valores aqui, entre {"{"} e {"}"}.
problem-fields = Escreva campos aqui, entre ( e ).
problem-number-too-far = Este número é baixo ou alto demais para este campo.
problem-unknown-field = Não existe um campo chamado { $found }. Os campos são { $known }.
problem-missing-field = Falta o campo { $field }.
problem-repeated = { $found } foi escrito duas vezes.
problem-unknown-option = { $found } não é uma opção. As opções são { $known }.
problem-name = Escreva um nome de 1 a { $most } caracteres, sem espaço no começo ou no fim.
problem-about = Escreva de 1 a { $most } caracteres em uma linha, sem espaço no começo ou no fim.
problem-tag = { $found } não é uma sigla. Escreva de duas a quatro letras maiúsculas ou números, como JAC.
problem-skill = Uma habilidade vai de { $least } a { $most }, e esta é { $found }.
problem-count = Escreva um número inteiro de { $least } a { $most } aqui. Este é { $found }.
problem-best-of = Uma partida tem no máximo 1, 3, 5 ou { $most } jogos, e aqui está { $found }.
problem-tournament-id = { $found } não é o id de um campeonato. Escreva como tournament:cbloko.
problem-key = { $found } não pode ser usado aqui. Escreva só letras minúsculas, números e _, como split_1.
problem-date = { $found } não é uma data. Escreva o ano, o mês e o dia, como 2006-03-14.
problem-start-dates = A data de roster tem que vir antes da data de season, e { $found } não vem.
problem-country = { $found } não é um país do jogo. Escreva o código ISO, como BR. Para o Reino Unido, escreva GB-ENG, GB-SCT, GB-WLS ou GB-NIR.
problem-language = { $found } não é um código de idioma. Escreva duas ou três letras minúsculas, como pt.
problem-region-id = { $found } não é o id de uma região. Escreva como region:brazil.
problem-background-id = { $found } não é o id de uma história. Escreva como background:analyst.
problem-portal-id = { $found } não é o id de um portal. Escreva como portal:menos.
problem-scene-id = { $found } não é o id de um desenho de notícia. Escreva como scene:arena.
problem-story-id = { $found } não é o id de uma matéria. Escreva como story:sweep_again.
problem-storyline-id = { $found } não é o id de um enredo. Escreva como storyline:sweep.
problem-excerpt-id = { $found } não é o id de um trecho. Escreva como excerpt:menos_result_1.
problem-quote-id = { $found } não é o id de uma fala. Escreva como quote:won_any_1.
problem-amount = Escreva um número inteiro maior que 0 aqui. Este é { $found }.
problem-locale = { $found } não é um idioma. Escreva como en ou pt-BR.
problem-colour = { $found } não é uma cor. Escreva como #e5203a.
problem-other-portal = { $portal } não escreve { $kind }. Só escreve { $writes }.
problem-facts-without-match = Só um desenho para Results pode precisar de fatos.
problem-two-subjects = Um trecho tem um storyline ou fatos em when, e não os dois.
problem-detail-for-any = Um Detail precisa ser sobre alguma coisa. Coloque um storyline, ou fatos em when.
problem-unknown-speaker = Uma fala de Player ou Teammate precisa de um fato sobre alguém do time em when. Uma de Winner ou Loser não pode ter nenhum.
problem-other-moment = { $fact } não serve aqui. Fatos sobre provocações são só para as partes e falas de uma matéria sobre isso, e essas não podem ter outros fatos.
problem-not-in-quote = Uma fala de Talker precisa de short em todos os idiomas de text: algumas palavras dela para um título, exatamente como estão lá. Nenhuma outra fala tem short.
problem-same-fact = { $fact } está aqui duas vezes. Deixe só um.
problem-never-together = { $one } e { $other } nunca acontecem na mesma partida.
problem-missing-names = Em { $language }, este texto precisa mencionar { $names }, e não menciona.
problem-no-part = { $portal } precisa de pelo menos um { $part } que sirva sempre, sem storyline, when, unless, side nem harsh. Um TauntTitle ou TauntSummary também pode ser um para AboutPlayer e outro para AboutTeam.
problem-no-part-after-win = { $portal } escreve sobre provocações depois de uma vitória, então precisa de pelo menos um { $part } que sirva sempre nessa hora, só com JustWon em when e sem unless. Também pode ser um com AboutPlayer e outro com AboutTeam ao lado de JustWon.
problem-no-shared-language = Os trechos de { $portal } precisam de pelo menos um idioma que todos tenham.
problem-paragraphs = Escreva de 1 a { $most } parágrafos.
problem-team-id = { $found } não é o id de um time. Escreva como team:jacare.
problem-role-id = { $found } não é o id de uma função. Escreva como role:mid.
problem-player-id = { $found } não é o id de um jogador. Escreva assim: player:pavio.
problem-package-id = { $found } não é o id de um pacote. Escreva como package:base.
problem-version = { $found } não é uma versão. Escreva três números, como 1.2.0.
problem-no-such-thing = Nada neste mundo tem o id { $id }.
problem-no-such-picture = Este pacote não tem uma imagem chamada { $path }. Escreva o caminho a partir da pasta do pacote, como teams/jacare.svg.
problem-not-a-picture = O jogo não consegue ler esta imagem. Ela precisa ser mesmo um arquivo SVG, PNG, JPEG ou WebP.
problem-logo-not-svg = Um logo precisa ser uma imagem SVG, e { $path } não é.
problem-not-a-scene = O desenho de uma notícia precisa ser um SVG com viewBox duas vezes mais largo do que alto, e { $path } não é.
problem-not-square = Esta imagem tem { $width } × { $height } pixels. Ela precisa ser quadrada.
problem-large-picture = Esta imagem tem { $side } × { $side } pixels. O máximo é { $most } × { $most }.
problem-big-picture = Esta imagem é grande demais. O máximo é { $most } KB.
problem-empty = É preciso ter alguma coisa aqui.
problem-weekdays = Escreva cada dia da semana uma vez, e pelo menos um, como [Saturday, Sunday].
problem-team-count = Esta fase tem { $found } times. Ela precisa de 2 a { $most }.
problem-no-such-stage = Nenhuma fase antes desta se chama { $stage }.
problem-no-such-places = { $stage } tem os lugares de 1 a { $most }. Escreva dois deles, com o melhor em from.
problem-place-twice = O lugar { $place } de { $stage } aparece duas vezes nesta lista.
problem-starts-on-free-day = O primeiro dia não é um dos dias da semana em days.
problem-too-early = { $stage } termina em { $ends }, e esta fase precisa começar depois disso.
problem-no-such-side = { $side } não existe aqui. Use uma posição que esta fase tem, ou uma partida que vem antes.
problem-side-twice = { $side } aparece duas vezes, então um time estaria em dois lugares.
problem-side-unused = Nada diz para onde vai { $side }. Use em uma partida ou em ranking.
problem-match-too-early = A partida { $match } precisa ser em um dia depois das que decidem seus times.
problem-no-weights = Dê um peso acima de 0 a pelo menos uma habilidade.
problem-no-start = Nada neste mundo diz quando uma carreira começa. Escreva aqui, por exemplo start: (season: "2027-01-04", roster: "2026-11-16").
problem-no-background = Este mundo não tem uma história para o técnico do usuário. Um pacote precisa de pelo menos uma, em backgrounds.

# The five roles of a MOBA. A mod can add others, with their own names.
role-top = Topo
role-jungle = Selva
role-mid = Meio
role-bot = Atirador
role-support = Suporte

# The user's own team
career-failed = Não foi possível ler sua carreira.
career-failed-help = O jogo não alterou o jogo salvo.
squad-failed = Não foi possível ler a equipe.
squad-failed-help = Nada foi alterado.
squad-players = Jogadores
squad-average-age = Idade média
squad-starters = Titulares
squad-starters-none = Nenhum jogador ainda
squad-starters-none-help = Este time não tem ninguém para jogar.
squad-substitutes = Reservas
squad-substitutes-none = Nenhum reserva ainda
squad-substitutes-none-help = Todos deste time são titulares.
squad-player = Jogador
squad-role = Função
squad-age = Idade
squad-count = { NUMBER($count) }
squad-average-age-value = { NUMBER($age, maximumFractionDigits: 1) }

# A página de um jogador. $player é o nickname
player-others = Resto do time
player-before = Anterior: { $player }
player-after = A seguir: { $player }
player-unknown = Não encontramos esta pessoa
player-unknown-help = Ela pode ser de outra carreira. Volte para a equipe.
player-failed = Não foi possível abrir esta página
player-failed-help = Seu último save está seguro.
player-nationality = Nacionalidade
player-no-team = Sem time
player-languages = Idiomas
# $language é como "inglês"
player-language =
    { $level ->
        [native] { $language } (língua materna)
        [fluent] { $language } (fluente)
        [good] { $language } (bom)
        [basic] { $language } (básico)
       *[very-basic] { $language } (poucas palavras)
    }
player-overview = Resumo
player-skills = Habilidades
player-talks = Conversas
player-now = Agora
player-form = Fase
player-personality = Personalidade
player-best-skills = Melhores habilidades
player-all-skills = Todas as habilidades
player-moba-skills = Habilidades de MOBA
player-general-skills = Habilidades gerais
player-ranges = Você conhece uma faixa para cada habilidade. O número real está em algum ponto dela.
skill = Habilidade
skill-now = Agora
# $role é como "Mid"
skill-counts-for = Conta para { $role }
skill-counts =
    { $counts ->
        [high] Muito
        [medium] Mais ou menos
        [low] Um pouco
       *[none] Nada
    }
skill-name =
    { $skill ->
        [mentality] Mentalidade
        [focus] Foco
        [tilt-resistance] Resistência ao tilt
        [communication] Comunicação
        [laning] Fase de rotas
        [farming] Farm
        [reflexes] Reflexos
        [accuracy] Precisão
        [kiting] Kiting
        [positioning] Posicionamento
        [improvisation] Improviso
        [support] Suporte
        [objective-control] Controle de objetivos
       *[game-sense] Leitura de jogo
    }
player-last-matches = Últimas partidas
player-all-matches = Todas as partidas
player-matches-none = Nenhuma partida ainda
player-matches-none-help = As partidas de { $player } vão aparecer aqui.
player-matches-won = Vitórias
# Como 7 – 6
player-games = Jogos ganhos e perdidos
player-match-day = Data
player-match-against = Contra
player-match-result = Resultado
# Abates, mortes e assistências
player-match-kda = K/D/A
player-match-mark = Atuação de { $player }
player-kda = { $kills }/{ $deaths }/{ $assists }
player-kda-spoken =
    { $kills ->
        [one] { $kills } abate
       *[other] { $kills } abates
    }, { $deaths ->
        [one] { $deaths } morte
       *[other] { $deaths } mortes
    }, { $assists ->
        [one] { $assists } assistência
       *[other] { $assists } assistências
    }
player-earlier-talks = Conversas anteriores
player-talks-none = Nenhuma conversa ainda
player-talks-none-help = Quando { $player } quiser conversar, você pode responder aqui ou na caixa de entrada.

# The bars around every page
bars-main = Principal
bars-collapse = Recolher a barra lateral
bars-expand = Expandir a barra lateral

# The pages that the bars open
place-home = Início
place-inbox = Caixa de entrada
place-news = Notícias
place-squad = Equipe
place-practice = Treinos
place-matches = Partidas
place-staff = Comissão
place-finances = Finanças
place-talent = Talentos
place-transfers = Transferências
place-tournaments = Campeonatos
place-meta = Meta
place-champions = Campeões
place-help = Ajuda
place-settings = Configurações
place-more = Mais
place-group-team = Equipe
place-group-market = Mercado
place-group-scene = Cenário
# Read after a place's name, such as "Inbox, 3 need you"
place-waiting =
    { $count ->
        [one] { $count } espera por você
       *[other] { $count } esperam por você
    }

settings-display = Tela
settings-leave = Menu inicial
settings-not-saved = O jogo não conseguiu salvar suas configurações.
settings-disk-full = O disco está cheio. Libere espaço e tente de novo.
settings-refused = Confira se o jogo pode gravar na pasta de dados e tente de novo.
settings-broken = O jogo não conseguiu ler suas configurações.
# $file is the name of a file
settings-broken-help = Agora ele usa as opções padrão. Seu arquivo antigo continua na pasta de dados, como { $file }.
settings-broken-read = Entendi

# O menu inicial
menu-resume = Retomar
menu-new = Novo jogo
menu-load = Carregar jogo
menu-editor = Editor de mundos
menu-quit = Sair
menu-soon = Em breve
menu-github = GitHub
menu-discord-soon = Discord, em breve
menu-report-soon = Relatar um problema, em breve
menu-no-browser = Seu navegador não abriu.
# $address is a web address
menu-no-browser-help = Acesse { $address } por conta própria ou tente de novo.

# The day it is in the game
career-today = { DATETIME($day, weekday: "long", day: "numeric", month: "long") }

# New game. The world and its people come from a package.
new-leave = Menu inicial
new-steps = Etapas
# Read after a step that is finished
steps-done = { $step }, pronto
new-back = Voltar
new-next = Avançar
new-start = Começar
new-starting = Começando sua carreira
new-failed = Sua carreira não começou.
new-world-changed = O mundo mudou ou não pode ser lido. Volte ao menu inicial e comece de novo.
new-no-world = O jogo não conseguiu ler o mundo dele.
new-no-world-help = Confira se a pasta chamada worlds está ao lado do jogo e tente de novo.
new-world = Mundo
new-world-question = Qual mundo?
new-world-base = Mundo base
new-world-ours = Vem com o jogo
new-world-season = Temporada { DATETIME($day, year: "numeric") }, MOBA
new-world-size =
    { $leagues ->
        [one] Uma liga
       *[other] { $leagues } ligas
    }, { $teams ->
        [one] { $teams } time
       *[other] { $teams } times
    }.
new-world-teams =
    { $teams ->
        [one] { $teams } time
       *[other] { $teams } times
    }
new-world-licence = Licença
new-world-install = Instalar um mundo
new-world-edit = Editar
region-brazil = Brasil
new-coach = Perfil
new-coach-question = Quem é você?
new-coach-picture = Foto
# The user's own picture of their coach
photo-own = Usar a minha
photo-another = Usar outro arquivo
photo-opening = Abrindo a sua foto
photo-kinds = PNG, JPEG ou WebP, até { $most } MB.
photo-yours = A sua foto
photo-unknown = “{ $file }” não é uma foto PNG, JPEG ou WebP. Salve em um desses formatos e tente de novo.
photo-damaged = O jogo não consegue abrir “{ $file }”. O arquivo pode estar corrompido. Escolha outro.
photo-heavy = “{ $file }” tem mais de { $most } MB. Salve uma cópia menor e tente de novo.
photo-large = “{ $file }” tem mais de { $most } megapixels. Salve uma cópia menor e tente de novo.
photo-too-small = “{ $file }” é pequena demais. Cada lado precisa ter pelo menos { $least } pixels.
photo-question = Qual parte da sua foto?
photo-help = Arraste o quadrado, ou clique onde deve ficar o meio dele.
photo-part = A parte que fica. As setas movem o quadrado.
photo-size = Tamanho
photo-smaller = Menor
photo-larger = Maior
photo-pixels = { $side } × { $side } pixels
photo-move = Mover
photo-left = Esquerda
photo-right = Direita
photo-up = Cima
photo-down = Baixo
# The names of the buttons above when they can't go further
photo-smallest = { $name }. O quadrado não pode ser menor.
photo-largest = { $name }. O quadrado não pode ser maior.
photo-edge = { $name }. O quadrado está na borda.
photo-in-game = No jogo
photo-blurry = Esta foto só tem { $width } × { $height } pixels, então pode ficar borrada em tamanho grande.
photo-copy = O jogo guarda uma cópia deste quadrado. O seu arquivo não muda.
dialog-cancel = Cancelar
photo-use = Usar esta parte
photo-cutting = Salvando a sua foto
coach-job =
    { $pronouns ->
        [she] Técnica
        [he] Técnico
       *[they] Comando técnico
    }
new-coach-name = Nome
new-coach-name-empty = Escreva seu nome.
new-coach-name-long = Escreva no máximo { $most } caracteres.
new-coach-name-refused = O jogo não consegue usar este nome. Mude na etapa Perfil.
new-coach-pronouns = Como devem se referir a você?
new-coach-pronouns-help = Sua foto não muda isso.
new-coach-pronouns-empty = Escolha uma opção.
new-coach-country = Nacionalidade
new-coach-country-example = Digite um país
new-coach-country-empty = Escolha um país da lista.
new-coach-country-count =
    { $count ->
        [one] { $count } país
       *[other] { $count } países
    }
new-coach-country-none = Nenhum país chamado “{ $typed }”
new-coach-background = Sua história
# O sistema tem os nomes de todos os outros países
country-england = Inglaterra
country-scotland = Escócia
country-wales = País de Gales
country-northern-ireland = Irlanda do Norte
# How people refer to someone
pronouns-she = Ela
pronouns-he = Ele
pronouns-they = Neutro, sem gênero quando possível
background-analyst = Analista
background-analyst-about = Você montava os drafts e revisava as partidas enquanto outra pessoa dava entrevista. Quem trabalha na área conhece você. A torcida, não.
background-assistant-coach = Ex-assistente
background-assistant-coach-about = Você tocou os treinos por anos enquanto outra pessoa falava com a imprensa. O elenco gostava de você, mas a vaga sempre ia para alguém de fora.
background-caster = Caster
background-caster-about = Você passou anos na transmissão explicando onde os times erravam. Agora é a sua vez de acertar, e os clipes continuam no ar.
background-former-pro = Ex-profissional
background-former-pro-about = Você jogou por anos, e até hoje comentam aquela final. Metade do elenco cresceu vendo você jogar.
background-new-face = Rosto novo
background-new-face-about = Você mandou um monte de e-mails e um time respondeu. No cenário, ninguém sabe quem você é.
background-solo-queue-legend = Lenda da solo queue
background-solo-queue-legend-about = Você pegou top 1 tantas vezes que os pros reclamavam de cair contra você. No palco, você nunca pisou.
background-streamer = Streamer
background-streamer-about = Você tem mais seguidores do que alguns times. Ninguém sabe se você entende de treino, mas todo mundo vai assistir.
# O que uma história muda, depois de um ícone que diz se é bom ou ruim
effect-close-rival-ranges = As faixas de OVR dos rivais têm 3 pontos, em vez de 5
effect-close-solo-queue-ranges = As faixas de OVR de quem joga solo queue têm 3 pontos, em vez de 5
effect-more-trust = No começo, seus jogadores confiam um pouco mais em você
effect-better-first-talks = Suas primeiras conversas individuais vão um pouco melhor
effect-better-team-talks = Suas conversas com o time funcionam um pouco melhor
effect-patient-board = O humor da diretoria cai mais devagar depois de derrotas
effect-gain-fans = Seu time ganha alguns fãs quando você chega
effect-less-trust = No começo, seus jogadores confiam um pouco menos em você
effect-less-trust-from-veterans = No começo, jogadores com mais de 25 anos confiam um pouco menos em você
effect-fewer-offers = No começo, você recebe menos propostas de trabalho
effect-harsher-news = As notícias são mais duras depois de maus resultados
effect-impatient-board = O humor da diretoria cai mais rápido depois de derrotas
effect-lose-fans = Sequências de derrotas custam mais fãs ao seu time
# What each picture of a coach shows, for people who can't see it
picture-coach-1 = Cabelo preto repartido ao meio, moletom preto
picture-coach-2 = Cabelo preto curto com franja, jaqueta azul-marinho
picture-coach-3 = Cachos escuros curtos, camiseta branca
picture-coach-4 = Cabelo castanho longo e ondulado, camisa de time azul-marinho
picture-coach-5 = Cabelo loiro bagunçado, fones no pescoço
picture-coach-6 = Tranças longas presas, moletom cinza
picture-coach-7 = Cabelo escuro para trás e barba curta, camisa polo azul-marinho
picture-coach-8 = Véu cinza, moletom azul-marinho
picture-coach-9 = Cabelo ruivo em coque, moletom cinza com capuz
picture-coach-10 = Cabelo platinado curto e aparelho auditivo, jaqueta verde
picture-coach-11 = Cabelo curto, barba e óculos redondos, moletom cinza
picture-coach-12 = Cachos grisalhos, camisa polo verde
picture-coach-13 = Cabelo preto curto e óculos finos, moletom branco com capuz
picture-coach-14 = Rabo de cavalo loiro-acobreado e sardas, jaqueta esportiva cinza
picture-coach-15 = Cabeça raspada e cavanhaque, camiseta verde
picture-coach-16 = Cabelo rosa ondulado até os ombros, camiseta preta
picture-coach-17 = Cabelo escuro ondulado até os ombros e barba cheia, jaqueta jeans preta
picture-coach-18 = Cabelo black power e óculos redondos grandes, camisa polo branca
picture-coach-19 = Cabelo preto liso e longo preso baixo, camisa de time azul-marinho
picture-coach-20 = Cabelo castanho grisalho repartido de lado, suéter cinza sobre camisa
picture-silhouette = Silhueta { $number }
new-team = Time
new-team-question = Qual time?
new-team-region = Região
new-team-none = Nenhum time
new-team-none-help = Este mundo não tem nenhum time para treinar.
new-team-unemployed = Sem time
new-team-starters = Time titular
new-team-ranges = São faixas até você trabalhar com eles.
# An OVR that isn't known exactly
ovr-range = { $least }–{ $most }
new-when = Início
new-when-question = Quando você começa?
new-when-season = Com a temporada
new-when-season-about = Jogue logo, com o elenco que já existe.
new-when-roster = Montar o elenco
new-when-roster-about = A janela de transferências está aberta. Em dezembro quase não há scrims, e a primeira partida é em janeiro.
new-when-day = { DATETIME($day, weekday: "long", day: "numeric", month: "long", year: "numeric") }
new-summary = Sua carreira
new-summary-coach = { $name }, { $background }
# $what is the name of a step, such as World
new-summary-change = Mudar: { $what }

# Load game
saves-failed = O jogo não conseguiu ver seus jogos salvos.
saves-failed-help = Confira se ele pode ler a pasta de dados e tente de novo.
saves-none = Nenhum jogo salvo ainda
saves-none-help = Suas carreiras aparecem aqui.
saves-none-import = Suas carreiras aparecem aqui. Você também pode trazer um jogo salvo de outro aparelho.
saves-unreadable = Não dá para ler
saves-unreadable-help = O jogo não sabe de quem é a carreira
saves-files =
    { $count ->
        [one] { $count } arquivo
       *[other] { $count } arquivos
    }
save-careers = Carreiras
save-career = Carreira
# One line in a list, with the team and the coach
save-career-name = { $team }, { $coach }
save-world-missing = { $title } { $version }, não instalado
save-saves = Jogos salvos
save-first-day = Primeiro dia
save-automatic = Automático
# The day it is in the game
save-day = { DATETIME($day, weekday: "long", day: "numeric", month: "long", year: "numeric") }
# When the save was made, on this computer's clock
save-made =
    { $day ->
        [today] Hoje, { DATETIME($when, hour: "2-digit", minute: "2-digit") }
        [yesterday] Ontem, { DATETIME($when, hour: "2-digit", minute: "2-digit") }
        [year] { DATETIME($when, day: "numeric", month: "long") }
       *[older] { DATETIME($when, day: "numeric", month: "long", year: "numeric") }
    }
save-load = Carregar
save-loading = Carregando
save-broken = O jogo não consegue ler este jogo salvo
save-broken-help = Este jogo salvo pode estar corrompido. Você ainda pode apagar.
save-broken-export = Este jogo salvo pode estar corrompido. Você ainda pode exportar para um relato de erro, ou apagar.
save-copy = Copiar os detalhes
save-copied = Copiado.
save-not-copied = O jogo não conseguiu copiar. Selecione o texto e copie por conta própria.
save-rename = Renomear
save-renaming = Renomeando
save-rename-question = Renomear este jogo salvo
save-name = Nome
save-rename-help = Um jogo salvo com um nome seu não é mais automático, então o jogo nunca o substitui.
save-bad-name = Escreva um nome de 1 a { $most } caracteres.
save-rename-full = O disco está cheio, então o jogo salvo ficou com o nome antigo.
save-rename-refused = O jogo salvo ficou com o nome antigo. Confira se o jogo pode gravar na pasta de dados.
save-delete = Apagar
save-deleting = Apagando
save-keep = Manter
save-delete-question = Apagar “{ $name }”?
save-delete-help =
    É de { DATETIME($day, weekday: "long", day: "numeric", month: "long", year: "numeric") }. { $others ->
        [0] É o único desta carreira, então a carreira também some.
        [one] O outro desta carreira fica.
       *[other] Os outros { $others } desta carreira ficam.
    } Não dá para desfazer.
save-delete-unreadable = O jogo não sabe dizer o que tem nele. Não dá para desfazer.
save-delete-career = Apagar carreira
save-delete-career-question = Apagar a carreira de { $coach } no time { $team }?
save-delete-career-help =
    { $count ->
        [one] O único jogo salvo some, de { DATETIME($first, day: "numeric", month: "long", year: "numeric") }.
       *[other] Os { $count } jogos salvos somem, de { DATETIME($first, day: "numeric", month: "long", year: "numeric") } a { DATETIME($last, day: "numeric", month: "long", year: "numeric") }.
    } Não dá para desfazer.
save-delete-all =
    { $count ->
        [one] Apagar o jogo salvo
       *[other] Apagar os { $count }
    }
save-not-deleted = O jogo não conseguiu apagar tudo. Confira se ele pode gravar na pasta de dados e tente de novo.

# Saves as files
# The name of a new file
save-file-name = { $coach }, { $team }, { DATETIME($day, day: "numeric", month: "long", year: "numeric") }
save-export = Exportar
save-exporting = Exportando
save-export-title = Exportar este jogo salvo
# $file is the name of a file, here and below
save-exported = “{ $file }” exportado.
save-export-own-folder = Essa pasta é do próprio jogo, e uma cópia ali poderia substituir outro jogo salvo. Escolha outra pasta.
save-export-full = Esse disco está cheio, então o jogo não exportou nada.
save-export-refused = O jogo não pode gravar ali. Escolha outra pasta.
save-import = Importar
saves-import = Importar um jogo salvo
save-importing = Importando
save-imported = “{ $name }” importado para a carreira de { $coach }.
save-import-already = Você já tem “{ $name }” da carreira de { $coach }. Ele está selecionado.
save-import-not-a-save = “{ $file }” não é um jogo salvo deste jogo.
save-import-newer = “{ $file }” vem de uma versão mais nova do jogo. Atualize o jogo e importe de novo.
save-import-other-version = “{ $file }” vem de outra versão do jogo, então esta não consegue ler.
save-import-damaged = O jogo não consegue ler “{ $file }”.
save-import-full = O disco está cheio, então o jogo não importou nada.
save-import-refused = O jogo não conseguiu copiar “{ $file }”. Confira se ele pode gravar na pasta de dados.

# Campeonatos
tournaments-failed = O jogo não conseguiu ler os campeonatos
tournaments-failed-help = Seu save não mudou. Tente de novo ou volte ao menu principal.
tournaments-none = Nenhum campeonato
tournaments-none-help = O mundo desta carreira não tem nenhum.
tournaments-leagues = Ligas
tournaments-league = Liga
tournaments-international = Internacionais
tournaments-event = Evento
tournaments-region = Região
tournaments-teams = Times
# O que acontece hoje num campeonato
tournaments-now = Agora
tournaments-this-split = Este split
# Lido depois do nome da liga em que o time de quem joga está
tournaments-yours = sua liga
tournament-title = Campeonato
tournament-failed = O jogo não conseguiu abrir este campeonato
tournament-failed-help = Seu save não mudou. Tente de novo ou volte aos campeonatos.
tournament-starts = Começa em { DATETIME($day, day: "numeric", month: "long") }
tournament-over = A temporada acabou
tournament-dates = { DATETIME($first, day: "numeric", month: "long") } a { DATETIME($last, day: "numeric", month: "long") }
tournament-teams =
    { $teams ->
        [one] { $teams } time
       *[other] { $teams } times
    }
# $region é um nome, como "Brasil"
tournament-region-teams =
    { $region }, { $teams ->
        [one] { $teams } time
       *[other] { $teams } times
    }
# Lido antes da escolha entre "Copa", "Split 1" e assim por diante
tournament-splits = Parte da temporada
# Lido antes das abas, como "Fase regular" e "Playoffs"
tournament-stages = Fases
stage-dates = De { DATETIME($first, day: "numeric", month: "long") } a { DATETIME($last, day: "numeric", month: "long") }
stage-waits-for-teams = Os times vêm da fase anterior.
stage-waits-for-split = O calendário sai quando o split anterior acabar.
stage-table = Tabela
stage-all-days = Todas as rodadas
standings-place = Posição
# O título de uma coluna estreita
standings-place-short = #
# Lido depois do nome do time de quem joga
standings-yours = seu time
standings-team = Time
standings-won = V
standings-lost = D
standings-last = Últimas
# Embaixo do nome da fase para onde essas posições levam
standings-skip =
    { $count ->
        [1] O primeiro pula a 1ª rodada
        [2] Os dois primeiros pulam a 1ª rodada
       *[other] Os { $count } primeiros pulam a 1ª rodada
    }
# $stage é o nome de uma fase seguinte, como "Playoffs"
standings-more =
    { $count ->
        [1] Mais uma vaga: { $stage }
        [2] Mais duas vagas: { $stage }
       *[other] Mais { $count } vagas: { $stage }
    }
standings-out = Fora
standings-out-note = O split acaba aqui
match-day = Rodada { $number }
match-day-today = Rodada { $number }, hoje
match-day-date = { DATETIME($day, weekday: "long", day: "numeric", month: "long") }
match-best-of = Melhor de { $games }
match-score = { $first } – { $second }
# $hour vai de 0 a 23
match-time = { $hour }:00

# As chaves
# $round é como as pessoas chamam uma partida. $number conta as outras rodadas.
# $first e $second são posições, como "5º"
bracket-round =
    { $round ->
        [final] Final
        [grand_final] Grande final
        [upper_final] Final superior
        [lower_final] Final inferior
        [semifinal] Semifinal
        [quarterfinal] Quartas de final
        [third_place] Terceiro lugar
        [lower] Inferior, { $number }ª rodada
        [places] { $first } contra { $second }
        [last_place] Última vaga
       *[number] { $number }ª rodada
    }
# Separa duas partidas com o mesmo nome, como "Semifinal A"
bracket-one-of = { $match }{"\u00A0"}{ $letter }
bracket-winner =
    { $round ->
        [final] Quem vencer a final
        [grand_final] Quem vencer a grande final
        [upper_final] Quem vencer a final superior
        [lower_final] Quem vencer a final inferior
        [semifinal] Quem vencer a semifinal
        [quarterfinal] Quem vencer nas quartas
        [third_place] Quem vencer o terceiro lugar
        [lower] Quem vencer a { $number }ª rodada inferior
        [places] Quem vencer { $first } contra { $second }
        [last_place] Quem vencer a última vaga
       *[number] Quem vencer a { $number }ª rodada
    }
bracket-loser =
    { $round ->
        [final] Quem perder a final
        [grand_final] Quem perder a grande final
        [upper_final] Quem perder a final superior
        [lower_final] Quem perder a final inferior
        [semifinal] Quem perder a semifinal
        [quarterfinal] Quem perder nas quartas
        [third_place] Quem perder o terceiro lugar
        [lower] Quem perder a { $number }ª rodada inferior
        [places] Quem perder { $first } contra { $second }
        [last_place] Quem perder a última vaga
       *[number] Quem perder a { $number }ª rodada
    }
# $place é uma posição, como "5º"
bracket-place = { $place }, { $stage }
# Uma posição na lista de times de um campeonato
bracket-seed = Time { $number }
bracket-two-places = { $first } e { $last }
bracket-places = { $first } a { $last }
bracket-day = { DATETIME($day, day: "numeric", month: "short") }
bracket-today = Hoje
bracket-part =
    { $part ->
        [lower] Chave inferior
        [final] Final
       *[upper] Chave superior
    }
# Lido antes da escolha entre as duas partes
bracket-parts = Parte da chave
# $stage é o nome de uma fase seguinte, como "Playoffs"
bracket-winner-goes-on = Quem vencer vai para: { $stage }
bracket-loser-is-out = Quem perder está fora
bracket-how = Como funciona
bracket-gives-places =
    { $count ->
        [1] Uma vaga: { $stage }
        [2] Duas vagas: { $stage }
       *[other] { $count } vagas: { $stage }
    }
bracket-gives-places-help = Para os outros times, o split acaba aqui.
# $places é como "5º e 6º"
bracket-second-chance = { $places } têm uma segunda chance
bracket-second-chance-help = Quem perder a primeira partida joga de novo.
bracket-must-win =
    { $times ->
        [2] { $places } precisam vencer duas vezes
       *[other] { $places } precisam vencer { $times } vezes
    }
bracket-must-win-help = Uma derrota acaba com o split deles.
bracket-two-losses = Uma derrota não é o fim
bracket-two-losses-help = Quem perde na chave superior vai para a inferior. Com a segunda derrota, está fora.
bracket-one-loss = Uma derrota é o fim
bracket-one-loss-help = Quem perde não pode mais ganhar o título.
bracket-skips-help = Ficaram nas melhores posições ({ $stage }).

# The bars of a career
# No article before the league, as its name can take "no" or "na"
career-place = { place-ordinal } lugar, <league>{ $league }</league>
# $stage é a fase em que o time ainda joga, como "Playoffs"
career-stage = { $stage }, <league>{ $league }</league>
career-continue = Continuar
# While time moves to the next day that needs the user
career-moving = Avançando
career-play-match = Jogar partida
career-not-moved = O jogo não conseguiu salvar o próximo dia.
career-damaged = Este save está danificado. Carregue outro. { $detail }

# Home and the day of a match
# $place is a number, such as 1
place-ordinal = { $place }º
standings = Classificação
next-match = Próxima partida
next-match-none = Nenhuma partida marcada
next-match-none-help = Até surgir uma, o tempo para toda segunda-feira.
matches-failed = O jogo não conseguiu ler suas partidas
matches-failed-help = Seu save não mudou. Tente de novo.
# $hour is from 0 to 23
match-today-at = Hoje, { $hour }:00
match-at = { DATETIME($day, weekday: "short", day: "numeric", month: "short") }, { $hour }:00
match-title = Partida
# Read before the title of a match's page
match-teams = { $us } contra { $them }.
match-leave = Voltar ao início
match-leave-help = Você pode voltar ao início até a partida começar.
match-rivals = O que você sabe sobre { $team }
match-play = Jogar
match-playing = Jogando
match-won = Vitória!
match-lost = Derrota
match-deciding = Jogo de desempate
# $part é um campeonato, ou uma fase como "Playoffs"
match-round-of = { $round }, { $part }
# Read in place of the large score
match-final = { $us } { $ours }, { $them } { $theirs }
match-changes = O que mudou
# $now and $before are places, such as "4th"
match-place-up = Subiu para { $now }, antes { $before }
match-place-down = Caiu para { $now }, antes { $before }
match-place-same = Ainda em { $now }
# O que vem depois de uma partida da chave. $round é como "Semifinal"
match-next = A seguir: { $round }
match-next-help = { DATETIME($day, weekday: "long", day: "numeric", month: "long") }
match-goes-on = Vaga garantida: { $stage }
match-goes-on-help = Seu time continua no split.
match-champion = Seu time ganhou o título!
match-champion-help = Não sobrou ninguém para vencer neste split.
match-out = Seu split acabou
match-out-help = O próximo tem um calendário só dele.
match-tie = Mais um jogo hoje
match-tie-help = Seu time está empatado com { $team }, e um único jogo decide a posição.
match-record = { $won ->
        [one] { $won } vitória
       *[other] { $won } vitórias
    } e { $lost ->
        [one] { $lost } derrota
       *[other] { $lost } derrotas
    }
match-to-home = Voltar ao início

# A caixa de entrada
# Lido quando uma mensagem chega
inbox-waiting =
    { $count ->
        [one] Uma mensagem espera por você
       *[other] { $count } mensagens esperam por você
    }
inbox-open = Pendentes
inbox-answered = Respondidas
inbox-none = Ninguém precisa de você hoje
inbox-none-help = Continuar avança até alguém precisar.
inbox-none-answered = Nenhuma resposta ainda
inbox-none-answered-help = O resultado de cada mensagem vai aparecer aqui.
inbox-failed = Não foi possível abrir a caixa de entrada
inbox-failed-help = Seu último jogo salvo está a salvo, e nenhuma mensagem se perdeu.
message-wants-to-talk = <player>{ $player }</player> quer conversar
# O assunto da conversa. $rival é o outro time da última partida
message-topic =
    { $topic ->
        [losing-streak] Derrotas seguidas
        [provoked] Provocações de { $rival }
        [hurt-by-rival] Provocações de { $rival }
       *[surprise-win] A vitória sobre { $rival }
    }
# O que a pessoa diz. $wording é 0, 1 ou 2, para não ser sempre igual
message-opening =
    { $topic ->
        [losing-streak]
            { $wording ->
                [0] “Perder de novo doeu. Acho que a culpa foi minha.”
                [1] “Mais uma derrota. Não consigo parar de pensar nisso.”
               *[2] “Não sei o que está acontecendo com a gente. São sempre os mesmos erros.”
            }
       *[surprise-win]
            { $wording ->
                [0] “Depois de { $rival }, acho que dá para ganhar de qualquer um.”
                [1] “Ganhamos de { $rival }! Ainda não caiu a ficha.”
               *[2] “Você viu isso? Ninguém achava que a gente ia ganhar de { $rival }.”
            }
    }
message-due-today = Responda hoje
message-due-by = Responda até { DATETIME($day, weekday: "long") }
# $words é uma lista, como "Tem cabeça quente e trabalha duro"
message-known = { $words }.
message-unknown = Você ainda não conhece { $player } bem.
message-trust =
    { $trust ->
        [none] Não confia em você.
        [doubts] Tem dúvidas sobre você.
        [some] Confia um pouco em você.
        [good] Confia em você.
       *[full] Confia totalmente em você.
    }
player-description =
    { $description ->
        [ambitious] tem ambição
        [easy-going] leva tudo numa boa
        [loyal] veste a camisa
        [restless] não para em time nenhum
        [hot-headed] tem cabeça quente
        [calm] mantém a calma
        [hard-working] trabalha duro
        [laid-back] vai no seu próprio ritmo
        [proud] se acha demais
        [modest] tem modéstia
        [team-player] pensa no time
       *[reserved] fala pouco
    }
message-unanswered = Se você não responder, { $player } vai achar que você não liga.
answer-listen = Ouvir
answer-encourage = Incentivar
answer-be-direct = Ir direto ao ponto
answer-demand-more = Exigir mais
answer-saving = Conversando
answer-not-saved = Não foi possível salvar sua resposta.
# O resultado da conversa
message-outcome =
    { $outcome ->
        [great] <player>{ $player }</player> está muito melhor
        [good] <player>{ $player }</player> gostou da conversa
        [cold] <player>{ $player }</player> não se convenceu
        [bad] <player>{ $player }</player> ficou com raiva de você
       *[ignored] <player>{ $player }</player> acha que você não liga
    }
message-you =
    { $approach ->
        [listen] Você ouviu
        [encourage] Você incentivou
        [be-direct] Você foi direto ao ponto
        [demand-more] Você exigiu mais
       *[none] Você não respondeu
    }
message-reply =
    { $approach ->
        [listen]
            { $outcome ->
                [great] “Valeu por me ouvir. Tirei um peso das costas.”
                [good] “Só de falar já ajudou.”
                [cold] “É isso? Você não vai dizer nada?”
               *[bad] “Eu queria sua ajuda, e você ficou só olhando.”
            }
        [encourage]
            { $outcome ->
                [great] “Eu precisava ouvir isso. Pode contar comigo.”
                [good] “Valeu, coach. Ajudou.”
                [cold] “Valeu, mas isso não muda nada.”
               *[bad] “Não preciso de elogio vazio.”
            }
        [be-direct]
            { $outcome ->
                [great] “É verdade. Ainda bem que alguém falou.”
                [good] “Justo. Vou trabalhar nisso.”
                [cold] “Dava para falar com mais jeito.”
               *[bad] “Vim conversar, e você me ataca?”
            }
       *[demand-more]
            { $outcome ->
                [great] “Boa. Eu também quero mais. Bora!”
                [good] “Beleza. Dá para melhorar.”
                [cold] “Já estou fazendo o que posso.”
               *[bad] “Para você nunca está bom, né?”
            }
    }
message-trust-title = Confiança
message-trust-change =
    { $outcome ->
        [great] Confia mais em você do que antes
        [good] Confia mais em você do que antes
       *[other] Confia menos em você do que antes
    }
message-left =
    { $count ->
        [0] Nenhuma mensagem restante.
        [one] Falta uma mensagem.
       *[other] Faltam { $count } mensagens.
    }
message-next = Próxima mensagem
message-from = De
message-about = Assunto
message-answer = Sua resposta
message-when = Quando
message-outcome-title = O que aconteceu
message-day = { DATETIME($day, weekday: "short", day: "numeric", month: "short") }
message-answered =
    { $approach ->
        [listen] Ouviu
        [encourage] Incentivou
        [be-direct] Foi direto ao ponto
        [demand-more] Exigiu mais
       *[none] Sem resposta
    }
message-result =
    { $outcome ->
        [great] Ficou muito melhor
        [good] Gostou da conversa
        [cold] Não se convenceu
        [bad] Ficou com raiva de você
       *[ignored] Achou que você não liga
    }
# Continuar, com mensagens no último dia
leave-question =
    { $count ->
        [one] Deixar uma mensagem sem resposta?
       *[other] Deixar { $count } mensagens sem resposta?
    }
leave-effect = { $player } vai achar que você não liga.
leave-help = Depois não dá mais para responder.
leave-answer =
    { $count ->
        [one] Responder
       *[other] Responder todas
    }

# As notícias
article-read = Ler a matéria
# $when is today, yesterday or older
article-day =
    { $when ->
        [today] Hoje
        [yesterday] Ontem
       *[older] { DATETIME($day, day: "numeric", month: "long") }
    }
article-date = { DATETIME($day, weekday: "long", day: "numeric", month: "long") }
article-more = Mais de { $portal }
# O que alguém disse, em uma matéria.
quoted = “{ $text }”
article-unknown = Esta matéria não está aqui
article-unknown-help = Ela pode ser de outra carreira. Volte para as notícias.
# Abaixo de uma matéria com provocações. $wording é 0, 1 ou 2, para não ser sempre igual
provoked-read = <player>{ $player }</player> leu a matéria
provoked-team-read = Seu time leu a matéria
provoked-line =
    { $reaction ->
        [motivated]
            { $wording ->
                [0] “Li o que { $rival } falou. Agora tô com ainda mais vontade de jogar essa partida.”
                [1] “Vi a matéria agora, coach. Quero que o jogo chegue logo pra gente responder no palco.”
               *[2] “Li a entrevista de { $rival }. Na real, isso só me fez querer vencer ainda mais.”
            }
        [unmoved]
            { $wording ->
                [0] “Li o que { $rival } disse. Pra mim não muda nada, vou jogar do mesmo jeito.”
                [1] “Vi a matéria, coach. Nem me importei muito, tô focando só no nosso treino.”
               *[2] “{ $rival } pode falar o que quiser. A gente só precisa fazer o nosso jogo.”
            }
       *[hurt]
            { $wording ->
                [0] “Li o que { $rival } falou. Não vou mentir, isso me incomodou bastante.”
                [1] “Vi a matéria agora. Fiquei pensando nisso desde que li, tá difícil ignorar.”
               *[2] “O que { $rival } falou me deixou mal, coach. Sei que devia ignorar, mas não tá fácil.”
            }
    }
provoked-reaction =
    { $reaction ->
        [motivated] Com mais motivação para a partida de { DATETIME($day, weekday: "long") }
        [unmoved] Nem se importou
       *[hurt] Perdeu um pouco de moral
    }
provoked-team = Todo mundo tem mais motivação para a partida de { DATETIME($day, weekday: "long") }
# O mesmo depois de uma derrota, quando ninguém sabe se os times jogam de novo
provoked-line-after-defeat =
    { $reaction ->
        [motivated]
            { $wording ->
                [0] “Acabei de ler o que { $rival } falou na entrevista. Quero muito jogar contra esse time de novo.”
                [1] “Li a matéria agora, coach. Não vou responder nada, só quero ganhar desse time da próxima vez.”
               *[2] “Li a matéria. Tomara que a gente jogue contra esse time de novo logo, quero muito essa vitória.”
            }
        [unmoved]
            { $wording ->
                [0] “Li a matéria, coach. Não me importo com o que saiu, o fato é que a gente perdeu.”
                [1] “{ $rival } pode falar o que quiser na entrevista. A gente perdeu, isso não muda nada.”
               *[2] “Já li a matéria, tô de boa. A gente perdeu e acabou, não tem mais o que falar.”
            }
       *[hurt]
            { $wording ->
                [0] “Perder já tava ruim, coach. Ler o que { $rival } falou na entrevista só deixou tudo pior.”
                [1] “Li a matéria depois de perder e me incomodou bastante. Só tô avisando, não precisa falar nada.”
               *[2] “Li o que { $rival } disse e achei que não ia ligar, mas depois da derrota fiquei bem mal.”
            }
    }
provoked-reaction-after-defeat =
    { $reaction ->
        [motivated]
            { $split ->
                [over] Com mais motivação, mas o split já acabou
               *[on] Com mais motivação se os times se enfrentarem de novo neste split
            }
        [unmoved] Nem se importou
       *[hurt] Perdeu um pouco de moral
    }
provoked-team-after-defeat =
    { $split ->
        [over] Todo mundo tem mais motivação, mas o split já acabou
       *[on] Todo mundo tem mais motivação se os times se enfrentarem de novo neste split
    }
provoked-talk = Conversar com { $player }
provoked-how = Como você conversa com { $player }?
provoked-none-left = Você não pode começar mais conversas hoje. Amanhã dá para conversar de novo.
provoked-reply =
    { $approach ->
        [listen]
            { $outcome ->
                [great] “Curti muito você perguntar o que eu acho, coach. Faz diferença quando você me ouve assim.”
                [good] “Valeu por perguntar minha opinião. Sempre bom conversar sobre essas coisas antes do jogo.”
                [cold] “Na real, não tenho nada pra falar sobre essa entrevista. Essa conversa não muda muita coisa.”
               *[bad] “Não tô a fim de falar dessa matéria agora. Não entendo por que a gente tá nesse assunto.”
            }
        [encourage]
            { $outcome ->
                [great] “Ouvir isso de você significa muito pra mim, coach. Valeu por confiar no meu jogo.”
                [good] “É bom ouvir isso de você. Legal saber que você pensa assim do meu jogo.”
                [cold] “Eu já sei o quanto eu jogo. Isso não muda nada pra mim.”
               *[bad] “Por que você tá me elogiando assim? Você acha que eu preciso ouvir isso agora?”
            }
        [be-direct]
            { $outcome ->
                [great] “Era bem isso que eu queria ouvir antes do jogo. Gosto quando você diz o que eu tenho pra melhorar.”
                [good] “Faz sentido o que você falou. Vou prestar atenção nisso no jogo.”
                [cold] “Eu já sabia disso tudo. Já tava planejando ajustar essas coisas no jogo.”
               *[bad] “Precisava falar dos meus erros bem agora? Não é hora pra isso, coach.”
            }
       *[demand-more]
            { $outcome ->
                [great] “Eu também quero essa vitória. Gosto muito quando você pede isso pra mim.”
                [good] “Concordo com você. A gente vai entrar pra ganhar o próximo jogo.”
                [cold] “Eu sempre quero ganhar qualquer jogo. Pedir isso pra próxima partida não faz diferença.”
               *[bad] “Eu não comecei nada disso. Não é justo você me pressionar por algo que eu não fiz.”
            }
    }
# O mesmo, de alguém que se magoou com a provocação
hurt-reply =
    { $approach ->
        [listen]
            { $outcome ->
                [great] “Valeu por me ouvir, coach. Eu precisava muito falar sobre isso, agora tô bem melhor.”
                [good] “Ajudou poder falar sobre isso. Agora já consigo focar melhor no jogo.”
                [cold] “Eu falei o que tava pensando, mas não mudou muita coisa. Continuo igual.”
               *[bad] “Falar disso só me deixou pior. Era melhor a gente nem ter falado sobre essa entrevista.”
            }
        [encourage]
            { $outcome ->
                [great] “Eu precisava ouvir isso de você, coach. Agora tô confiante de novo pro jogo.”
                [good] “Valeu por lembrar disso. Saber que você confia no meu jogo já ajuda bastante.”
                [cold] “Eu sei que você tá tentando ajudar, mas elogio agora não tá fazendo diferença.”
               *[bad] “Parece que você só tá falando isso pra agradar. Agora tô duvidando ainda mais do meu jogo.”
            }
        [be-direct]
            { $outcome ->
                [great] “Era exatamente disso que eu precisava, coach. Agora eu sei bem o que ajustar pra próxima partida.”
                [good] “Faz sentido o que você apontou. Pensar no que eu preciso melhorar no jogo já ajuda.”
                [cold] “Entendi o que você quer que eu melhore, mas agora não tô conseguindo pensar nisso.”
               *[bad] “A entrevista já tava me incomodando e agora você só aponta meus erros. Isso piorou tudo.”
            }
       *[demand-more]
            { $outcome ->
                [great] “Pode deixar, coach. Eu precisava ouvir isso, vou entrar no palco pra ganhar esse jogo.”
                [good] “Verdade, no fim o que importa é vencer lá no palco. Isso já me ajuda a focar.”
                [cold] “Eu já sei que a gente tem que ganhar no palco. Falar isso agora não muda nada.”
               *[bad] “Cobrar essa vitória agora só me deixa pior. Já tá difícil lidar com tudo isso.”
            }
    }
provoker-title = <player>{ $player }</player> provocou { $team }
provoker-revenge = { $team } vai querer dar o troco na partida de { DATETIME($day, weekday: "long") }
provoker-revenge-after-win =
    { $split ->
        [over] { $team } quer dar o troco, mas o split já acabou
       *[on] { $team } vai querer dar o troco se os times se enfrentarem de novo neste split
    }
provoker-back = Apoiar { $player }
provoker-tone-down = Pedir para maneirar
provoker-quiet = Se você pedir isso, { $player } fica { $days } dias sem provocar ninguém.
provoker-told =
    { $stand ->
        [back] Você apoiou { $player }
       *[tone-down] Você pediu para { $player } maneirar
    }
provoker-reply =
    { $stand ->
        [back]
            { $wording ->
                [0] “Que bom que você concorda, coach. Eu só falei o que eu realmente penso.”
                [1] “Valeu por me apoiar nisso. Agora é só jogar bem e provar tudo no palco.”
               *[2] “Fico feliz de ouvir isso. Eu confio no nosso time e quis falar sem medo.”
            }
       *[tone-down]
            { $wording ->
                [0] “Tá bom, coach, eu paro. Só acho que não falei nada demais.”
                [1] “Entendi, não vou mais falar disso em entrevista. Mas continuo achando que eu tinha razão.”
               *[2] “Beleza, vou evitar esse tipo de comentário. Só não entendo por que virou esse problema todo.”
            }
    }
provoker-backed-after-win =
    { $wording ->
        [0] “Valeu, coach. Achei que você ia reclamar da entrevista, ainda bem que você concorda.”
        [1] “Pois é, a gente ganhou. Eu só falei o que eu pensava na entrevista e não me arrependo.”
       *[2] “Valeu por me apoiar nisso. Ajuda muito saber que tá tudo bem falar assim depois de ganhar.”
    }
news-older = Mostrar notícias mais antigas
news-none = Nenhuma notícia ainda
news-none-help = As primeiras matérias chegam com as primeiras partidas.
news-failed = Não foi possível abrir as notícias
news-failed-help = Seu último save está seguro. Tente de novo.
