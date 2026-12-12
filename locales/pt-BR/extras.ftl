# Não estão no original: renovar o elenco inteiro, bicho pela vitória e energia nas partidas.

renew-all-title = Renovar contratos do elenco
renew-all-intro = Desmarque quem você não quer renovar. Cada jogador assina pelo salário que aceitaria na tela de contrato dele, dentro do teto salarial. O tempo novo é somado ao fim do contrato atual.
renew-all-header-player = Jogador
renew-all-header-until = Contrato até
renew-all-header-salary = Salário
renew-all-payroll = Folha mensal: { $before } → { $after }
renew-all-button = { $count ->
    [0] Renovar contratos
    [1] Renovar 1 contrato
   *[other] Renovar { $count } contratos
}
renew-all-done = { $count ->
    [1] 1 contrato renovado.
   *[other] { $count } contratos renovados.
}

lineup-incentive = Bicho pela vitória
lineup-incentive-none = Nenhum
lineup-incentive-normal = Normal
lineup-incentive-double = Dobrado
lineup-incentive-triple = Triplo
lineup-incentive-tip = Os jogadores rendem mais, cansam um pouco mais e o clube só paga quando vence: { $percent }% da folha mensal do elenco. O mesmo bicho ou maior não repete no jogo seguinte.
lineup-incentive-terms = Os jogadores rendem { $boost }% a mais, cansam { $tiring }% a mais e o clube paga { $cost } a cada vitória.
lineup-incentive-capped = Depois do { $last } do último jogo, este aceita até { $max }.
lineup-incentive-capped-tip = O mesmo bicho ou maior não repete em dois jogos seguidos.
lineup-incentive-off = Sem bicho, o time joga normal e não paga nada.

preferences-check-energy = Energia conta nas partidas e passa de um jogo para o outro

national-offer-title = Convite de seleção
national-offer-intro = Estas seleções querem você como técnico. Você continua no { $club }.
national-offer-intro-free = Estas seleções querem você como técnico.
national-offer-coach = Técnico atual: { $coach }
national-offer-accept = Aceitar
national-offer-refuse = Recusar todas
national-offer-taken = Você é o novo técnico da seleção: { $team }.
national-offer-gone = Essa seleção não está mais disponível.
home-national-leave = Deixar a seleção
home-national-leave-confirm = Clique de novo no botão vermelho para deixar a seleção
home-national-left = Você deixou a seleção.
home-national-call = Convocação
toolbar-my-club = Meu Clube
toolbar-national-team = Seleção
squad-count-national = { $covers ->
        [0] { $count }/{ $max }
       *[other] { $count }/{ $max } (+{ $covers })
    }
squad-count-national-tip = { $covers ->
        [one] 1 temporário no lugar de um lesionado
       *[other] { $covers } temporários no lugar de lesionados
    }
national-call-title = Convocação: { $team }
national-call-intro = O jogo convoca os melhores todo ano. Até a próxima convocação, você chama e dispensa quem quiser. Com um convocado lesionado, dá para chamar um temporário além do limite.
national-call-squad = Convocados: { $count } de { $max }
national-call-pool = Jogadores do país
national-call-search = Buscar pelo nome
national-call-all = Todos
national-call-pos-0 = Goleiros
national-call-pos-1 = Laterais
national-call-pos-2 = Zagueiros
national-call-pos-3 = Meias
national-call-pos-4 = Atacantes
national-call-header-player = Jogador
national-call-header-club = Clube
national-call-header-age = Idade
national-call-header-strength = Força
national-call-call = Chamar
national-call-drop = Dispensar
national-call-full = A lista já tem { $max } jogadores
national-call-short = A seleção precisa de pelo menos { $min } jogadores
national-call-no-club = Sem clube
national-call-empty = Nenhum jogador encontrado
national-call-close = Fechar
national-call-injured = Lesionado até { $date }
national-call-injured-line = { $free ->
        [0] { $injured ->
                [one] 1 lesionado, com temporário convocado.
               *[other] { $injured } lesionados, com temporários convocados.
            }
        [one] Lesionados: { $injured }. Dá para chamar 1 temporário além do limite.
       *[other] Lesionados: { $injured }. Dá para chamar { $free } temporários além do limite.
    }
national-call-cover-tag = TEMPORÁRIO
national-call-cover-tip = Convocado no lugar de { $name }, que está lesionado
national-call-call-cover = Chamar como temporário no lugar de { $name }
national-cover-title = Fim de lesão
national-cover-text = { $injured } se recuperou da lesão. { $cover } foi convocado no lugar dele. Quer manter { $cover } na seleção?
national-cover-keep = Manter { $name }
national-cover-release = Dispensar { $name }
national-cover-pick = Com ele a convocação fica com { $count } de { $max }. Escolha quem sai:
national-cover-back = Voltar
message-subject-detail = { $subject }: { $text }
message-title-77 = Parabéns pelo título ({ $competition })! A torcida ficou muito satisfeita com mais essa conquista!
message-title-76 = Parabéns pelo título ({ $competition })! Essa conquista nos dá ainda mais confiança em seu trabalho!
message-title-78 = Excelente trabalho! Um título como esse ({ $competition }) é o sonho de qualquer time. Parabéns!
message-prize-round = Você recebeu { $amount } de premiação pela vitória { $round } ({ $competition }).
message-prize-round-unknown = Você recebeu { $amount } de premiação por uma vitória no mata-mata ({ $competition }).
message-prize-place = Você recebeu { $amount } de premiação pelo { $place }º lugar na classificação final ({ $competition }).
message-prize-place-unknown = Você recebeu { $amount } de premiação pela classificação final ({ $competition }).
round-in-preliminary-1 = na Preliminar 1
round-in-preliminary-2 = na Preliminar 2
round-in-preliminary-stage = na Fase Preliminar
round-in-first-stage = na Primeira Fase
round-in-pre-round-of-16 = nas Pré-Oitavas
round-in-round-of-16 = nas Oitavas
round-in-quarterfinal = nas Quartas
round-in-semifinal = na Semifinal
round-in-final = na Final
round-in-decider = na Decisão
round-in-playoff-decider = na Decisão da Vaga
round-in-league-playoff = no Playoff
round-in-preliminary-r1 = na Preliminar R1
round-in-preliminary-r2 = na Preliminar R2
play-wrong-team = Hoje o jogo é de outro time: { $team }. Abra o menu { $menu } para escalar.
play-wrong-team-next = O próximo jogo é de outro time: { $team }, em { $date }. Abra o menu { $menu } para avançar até ele.
play-pick-other = Falta escalar { $team } para o jogo de hoje. Abra o menu { $menu }.
friendly-answer-busy-national = { $club } já tem jogo perto desta data
message-subject-36 = Amistoso marcado
message-friendly-teams = { $home } x { $away }
message-friendly-body = A federação marcou um amistoso da seleção: { $teams }, em { $date }. Para marcar outros, use Jogos Amistosos na Agenda do menu Seleção.
competition-kind-friendly = Amistoso
friendly-search-national = Buscar seleção…
lineup-unavailable-title = Fora deste jogo
lineup-tip-buff = Na partida: { $base } + { $buff } ({ $parts })
lineup-tip-part-stars = estrelas +{ $value }
lineup-tip-part-incentive = bicho +{ $value }
lineup-tip-yellow-1 = 1 cartão amarelo nesta competição
lineup-tip-yellow-2 = 2 cartões amarelos: o próximo suspende
sell-player-unsold = Ninguém pagou { $price } por ele.
sell-player-best-bid = Maior lance: { $club }, { $price }
sell-player-no-bid = Nenhum clube fez lance agora.
sell-player-sell-to = Vender para { $club }
sell-player-keep = Manter à venda
sell-player-keep-tip = Ele segue à venda por { $price } e o jogo tenta vender de novo nos próximos dias.
sell-player-take-out = Cancelar venda
sell-player-take-out-tip = Ele sai da venda. Depois você pode tentar outro preço.
sell-player-listed-now = Hoje ele está à venda por { $price }.
squad-offer-listed = Ele está à venda por { $price }.
squad-offer-not-listed = Ele não está à venda.
squad-offer-offers = { $club } oferece
squad-offer-wants-loan = { $club } quer emprestado
squad-offer-no-fee = Sem taxa
squad-offer-above = { $percent }% acima do valor
squad-offer-below = { $percent }% abaixo do valor
squad-offer-even = No valor de mercado
squad-offer-starter = Titular
squad-offer-reserve = Reserva
squad-offer-graduate = Cria da base
squad-offer-under-20 = Sub-20
squad-offer-overall = Overall
squad-offer-strength = Força
squad-offer-games = Jogos
squad-offer-goals = Gols
squad-offer-assists = Assist.
squad-offer-average = Nota
squad-offer-value = Valor de mercado
squad-offer-salary = Salário
squad-offer-contract = Contrato até
squad-offer-career-goals = Gols na carreira
squad-offer-energy = Energia

player-search-check-silver = Prata

# Não está no original: o cargo na seleção (confirmação, trava, confiança, notas da federação
# e prêmios da Copa do Mundo)
national-call-locked = { $competition }: convocação travada até a seleção cair ou ser campeã.
national-call-locked-day = { $competition }: no dia do jogo a convocação fica travada.
national-confirm-title = Convocação: { $competition }
national-confirm-short = { $team } estreia contra { $rival }. Depois do primeiro jogo a lista fica travada até a seleção cair ou ser campeã, e lesionado não abre vaga.
national-confirm-qualifiers = { $team } joga contra { $rival }. Nas eliminatórias a lista só fica travada nos dias de jogo.
national-confirm-target = Meta da federação: { $target }.
national-confirm-squad = Convocados ({ $count })
national-confirm-injured = Lesionado
national-confirm-go = Seguir com estes { $count }
national-confirm-change = Ajustar antes
national-confirm-done = Convocação confirmada.
national-confirm-later = Faça os ajustes e clique em Escalar time para confirmar a convocação.
national-target-1 = ser campeão
national-target-2 = chegar à final
national-target-4 = chegar à semifinal
national-target-8 = chegar às quartas de final
national-target-16 = chegar às oitavas de final
national-target-none = sem meta, fazer um bom papel
national-target-place = { $place ->
    [1] classificar
   *[other] sem meta, fazer um bom papel
}
national-reached-1 = foi campeã
national-reached-2 = perdeu a final
national-reached-4 = caiu na semifinal
national-reached-8 = caiu nas quartas de final
national-reached-16 = caiu nas oitavas de final
national-reached-groups = caiu na fase de grupos
national-reached-knockout = caiu no mata-mata
national-score = { $home } { $home_goals } x { $away_goals } { $away }
national-line = { $score } ({ $competition })
national-friendly = amistoso
message-subject-37 = Seleção
message-subject-38 = Copa do Mundo
national-subject-30 = aviso da federação
national-subject-31 = demissão
national-subject-40 = campeões do mundo
national-subject-41 = Copa do Mundo: convocados
national-note-1-0 = Boa vitória: { $line }. A federação aprova o trabalho.
national-note-1-1 = { $line }. Resultado dentro do esperado, siga assim.
national-note-2-0 = Goleada! { $line }. A torcida saiu do estádio cantando.
national-note-2-1 = { $line }. Atuação de gala, a federação está muito satisfeita.
national-note-3-0 = Vitória de peso: { $line }. Bater um time mais forte vale muito.
national-note-3-1 = { $line }. Pouca gente esperava, e a federação comemora junto com a torcida.
national-note-4-0 = Empate: { $line }. Nada grave, mas dá para render mais.
national-note-4-1 = { $line }. Jogo equilibrado e resultado justo.
national-note-5-0 = { $line }. Empatar com um time mais forte foi visto com bons olhos.
national-note-5-1 = Bom empate: { $line }. Segurar esse adversário não é pouco.
national-note-6-0 = { $line }. Empatar com um time mais fraco não agradou a federação.
national-note-6-1 = Tropeço: { $line }. A torcida esperava vitória e cobrou na saída.
national-note-7-0 = Derrota: { $line }. A federação espera reação no próximo jogo.
national-note-7-1 = { $line }. Resultado ruim, é preciso corrigir rápido.
national-note-8-0 = { $line }. Perder para um time mais fraco é inaceitável, a federação está muito incomodada.
national-note-8-1 = Vexame: { $line }. A torcida vaiou e a federação quer explicações.
national-note-9-0 = Goleada sofrida: { $line }. A federação está furiosa e a torcida pede mudanças.
national-note-9-1 = { $line }. Atuação vergonhosa, isso não pode se repetir.
national-note-10-0 = { $line }. Derrota para um time mais forte. A federação entende, mas quer ver evolução.
national-note-10-1 = { $line }. Perder para esse adversário era possível. Fica a lição.
national-note-20 = Campeão: { $competition }! A federação e a torcida estão em festa.
national-note-21 = { $competition }: a meta era { $target }, e a seleção { $reached }. Missão cumprida, a federação está satisfeita.
national-note-22 = { $competition }: a meta era { $target }, mas a seleção { $reached }. A federação ficou decepcionada.
national-note-23 = { $competition }: a meta era { $target }, e a seleção { $reached }. Fracasso, seu cargo está em risco.
national-note-24 = { $competition }: a seleção { $reached }, como já se esperava.
national-note-24-knockout = { $competition }: ninguém esperava muito, e a seleção { $reached }. Boa campanha.
national-note-25 = { $competition }: a seleção terminou em { $place }º e está classificada. Objetivo cumprido.
national-note-25-playoff = { $competition }: a seleção passou pela repescagem e está classificada. Objetivo cumprido.
national-note-26 = { $competition }: a seleção terminou em { $place }º e ficou fora. A federação está revoltada, seu cargo está em risco.
national-note-26-playoff = { $competition }: a seleção caiu na repescagem e ficou fora. A federação está revoltada, seu cargo está em risco.
national-note-27 = { $competition }: a seleção terminou em { $place }º e não se classificou, como já se esperava.
national-note-27-playoff = { $competition }: a seleção caiu na repescagem, como já se esperava.
national-note-28 = { $competition }: a seleção terminou em { $place }º e está classificada! Pouca gente acreditava, a torcida está em festa.
national-note-28-playoff = { $competition }: a seleção passou pela repescagem e está classificada! Pouca gente acreditava, a torcida está em festa.
national-note-30 = A federação perdeu a paciência com os resultados. Se não melhorar logo, você será demitido do cargo de técnico da seleção.
national-note-31 = A federação decidiu pela sua demissão: os resultados ficaram muito abaixo do esperado. Você segue no comando do seu clube.
national-note-40 = Os { $count } campeões do mundo ganham o selo de campeão ao lado do nome, passam a valer mais no mercado e crescem nos jogos de mata-mata. A seleção ganhou uma estrela dourada sobre a bandeira.
national-note-41 = A Copa do Mundo pagou { $amount } pelos { $players } jogadores que o clube cedeu.
national-note-41-champions = A Copa do Mundo pagou { $amount } pelos { $players } jogadores que o clube cedeu. { $champions } deles foram campeões do mundo, e a torcida está orgulhosa.
home-national-board = Confiança federação:
home-national-board-tip = A confiança da federação no seu trabalho. Cai com derrotas, mais ainda para seleções mais fracas, e com metas não cumpridas nos torneios. Abaixo de { $limit }%, você é demitido.
home-national-fans-tip = A confiança da torcida da seleção. Sobe com vitórias e goleadas, cai com derrotas.
player-world-cups = Campeão do mundo { $count ->
    [1] uma vez
   *[other] { $count } vezes
}
coach-world-cups = Campeão do mundo como técnico { $count ->
    [1] uma vez
   *[other] { $count } vezes
}

## Carga do treino
training-label-load = Carga do treino
training-load-light = Leve
training-load-moderate = Moderado
training-load-heavy = Pesado
training-load-light-terms = Evolução mais lenta (×0,8). Recupera 1 ponto de energia a mais por dia.
training-load-moderate-terms = Evolução e recuperação normais.
training-load-heavy-terms = Evolução mais rápida (×1,3). Recupera 1,5 ponto a menos por dia, e quem treina abaixo de 50% de energia pode se lesionar.
training-week = Esta semana: { $load } ({ $who })
training-week-assistant = escolha do auxiliar
training-week-yours = sua escolha
training-assistant-hint = Ele escolhe a carga: leve na semana de 2 jogos, moderado com o time cansado e pesado nas outras.
training-injury-subject = Lesão no treino: { $name }
training-injury-body = { $name } se machucou no treino pesado e fica { $days } dias fora.
coach-ranking-mode-prestige = Prestígio
coach-ranking-column-prestige = Prestígio
coach-ranking-column-world = Mundo
coach-ranking-detail-prestige = Prestígio: { $points } pontos ({ $place }º no mundo)
coach-ranking-offers-open = Seleções já podem te convidar.
coach-ranking-offers-missing = Faltam { $missing } pontos para as seleções te convidarem (mínimo { $min }).
coach-ranking-prestige-how = Prestígio soma títulos (os recentes valem mais), campanhas desta temporada e da anterior e anos de carreira. Quanto mais alto no ranking, mais forte a seleção que te chama.

## Not in the original: the version notes in the preferences
preferences-tab-options = Opções
preferences-tab-notes = Notas de versão
patch-notes-version = Versão { $version }
patch-notes-installed = Instalada
patch-notes-more = As notas das próximas versões chegam junto com a atualização. A janela Atualizações e versões, no menu Opções, mostra todas as versões publicadas.
patch-notes-1-0-0 =
    Primeira versão do TotalFoot
    • Novo nome, novo escudo e atualizações vindas do repositório do TotalFoot.
    • Banco de times próprio, com licença CC BY-SA 4.0.

    Carreira
    • Escolha do time em três passos: país, divisão e time, ou um time aleatório da divisão.
    • Um técnico humano por carreira.
    • Técnico automático pode ser desligado ao criar o jogo. Ligado, as premiações caem até 25%, na proporção dos jogos com ele.
    • Ranking de técnicos por prestígio. Seleções só convidam a partir de 25 pontos, e a força da seleção acompanha a sua posição no ranking.
    • Cargo na seleção com confiança própria, demissão, mensagens e prêmios da Copa.

    Energia, treino e lesões
    • Energia passa de um jogo para o outro. Jogo em casa cansa 10% menos e um jogo inteiro custa cerca de 34 pontos.
    • Carga do treino: leve, moderado ou pesado. Mais carga, mais evolução e menos descanso. Treino pesado pode lesionar quem treina cansado.
    • Idade conta: jovens recuperam mais rápido e se machucam menos. Os mais velhos cansam um pouco mais.
    • Médico na comissão técnica.

    Elenco e mercado
    • Bicho pela vitória mais barato e com folga: depois de um bicho, o jogo seguinte só aceita um menor.
    • Estrelas de prata, ouro e vermelha, com bônus em campo e no valor de mercado.
    • Prêmios de Zagueiro, Lateral e Meia de Ouro.
    • Mercado da Base, renovação de contratos do elenco inteiro e venda com o maior lance do leilão.
    • Oferta de compra com titular ou reserva, jogos, gols, overall, contrato e energia do jogador.
    • Propostas de patrocínio lado a lado, com o garantido e o máximo de cada uma.
    • Overall em Juniores e no Garimpo.
