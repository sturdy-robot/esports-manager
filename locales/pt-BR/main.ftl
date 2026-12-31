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
    }
world-good = Nenhum problema encontrado.
world-problems =
    { $count ->
        [one] { $count } problema encontrado.
       *[other] { $count } problemas encontrados.
    }

# O que há de errado em um arquivo de um pacote. O arquivo, a linha e o campo vêm antes.
problem-unreadable = O jogo não consegue ler isto. Confira se existe e se é um arquivo de texto.
problem-not-ron = O jogo não lê arquivos como este. Um pacote tem arquivos .ron e imagens .svg, e pode ter um README.md e um LICENSE.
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
problem-date = { $found } não é uma data. Escreva o ano, o mês e o dia, como 2006-03-14.
problem-start-dates = A data de roster tem que vir antes da data de season, e { $found } não vem.
problem-country = { $found } não é um código de país. Escreva duas letras maiúsculas, como BR.
problem-language = { $found } não é um código de idioma. Escreva duas ou três letras minúsculas, como pt.
problem-region-id = { $found } não é o id de uma região. Escreva como region:brazil.
problem-background-id = { $found } não é o id de uma história. Escreva como background:analyst.
problem-team-id = { $found } não é o id de um time. Escreva como team:jacare.
problem-role-id = { $found } não é o id de uma função. Escreva como role:mid.
problem-player-id = { $found } não é o id de um jogador. Escreva assim: player:pavio.
problem-package-id = { $found } não é o id de um pacote. Escreva como package:base.
problem-version = { $found } não é uma versão. Escreva três números, como 1.2.0.
problem-no-such-thing = Nada neste mundo tem o id { $id }.
problem-no-such-picture = Este pacote não tem uma imagem chamada { $path }. Escreva o caminho a partir da pasta do pacote, como teams/jacare.svg.
problem-not-a-picture = Isto não é uma imagem SVG.
problem-big-picture = Esta imagem é grande demais. O máximo é { $most } KB.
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
place-leagues = Ligas
place-meta = Meta
place-champions = Campeões
place-help = Ajuda
place-settings = Configurações
place-more = Mais
place-group-team = Equipe
place-group-market = Mercado
place-group-scene = Cenário
# Read after a place's name, such as "Inbox, 3 need you"
place-waiting = { $count } precisam de você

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
menu-no-saves = Nenhum jogo salvo ainda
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
