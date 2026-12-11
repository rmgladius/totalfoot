# O técnico automático desta cópia do jogo (não existe no original).

lineup-formation-auto = Automático (contra o adversário)
coach-auto = Técnico automático
coach-auto-tip = Escolhe a formação, os titulares, o banco e a tática contra cada adversário. Poupa quem está abaixo de 70% de energia e o pendurado quando o próximo jogo da competição é mais difícil. Na partida, ajusta a tática conforme o placar e faz as substituições: aos 60' e aos 75', e a qualquer momento para tirar um lesionado ou quem cair abaixo de 60% de energia. Os prêmios das competições vêm com até 25% a menos, na proporção dos jogos com ele ligado.
coach-tactics-locked = O técnico automático escolhe a tática. Desligue-o para escolher você.
coach-forecast = { $club } deve vir no { $style ->
        [1] ataque total
        [2] contra-ataque
       *[0] equilibrado
    }. Chances: vitória { $win }%, empate { $draw }%, derrota { $loss }%.
coach-suggestions-title = Sugestões do técnico
coach-change = Sai { $out }, entra { $in }
coach-reason-injured = Lesionado
coach-reason-booked = Com amarelo
coach-reason-tired = Cansado
coach-reason-keeper = Sem goleiro
coach-reason-stronger = Mais forte
coach-reason-attack = Mais ofensivo
coach-reason-defence = Mais defensivo
coach-chances = Vitória { $win }% → { $win-after }% · derrota { $loss }% → { $loss-after }%
coach-tactic = { $style ->
        [1] Ataque total
        [2] Contra-ataque
       *[0] Equilibrado
    }, marcação { $marking ->
        [1] pesada
        [2] muito pesada
       *[0] leve
    }, { $focus ->
        [1] pelas laterais
       *[0] pelo meio
    }
coach-tactic-label = Tática
coach-apply = Aplicar
coach-nothing = Nenhuma troca melhora o time agora.
coach-no-substitutions = Sem substituições restantes.
coach-spared = { $count ->
        [one] 1 poupado
       *[other] { $count } poupados
    }
coach-spared-tired = { $name }: cansado, { $energy }% de energia.
coach-spared-booked = { $name }: pendurado, o próximo jogo da competição é mais difícil.
