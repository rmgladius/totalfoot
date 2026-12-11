# Not in the game: the toasts (crates/app/src/notices.rs) and the support and community screen

## Contracts of the human club (eg.qr, also as a toast)
notice-contracts-ending-title = { $count ->
    [one] Contrato terminando
   *[other] Contratos terminando
}
notice-contracts-ending-body = { $count ->
    [one] { $names } termina o contrato em menos de 1 mês.
   *[other] { $count } jogadores terminam o contrato em menos de 1 mês: { $names }.
}
notice-contracts-ended-title = { $count ->
    [one] Contrato encerrado
   *[other] Contratos encerrados
}
notice-contracts-ended-body = { $count ->
    [one] { $names } teve o contrato encerrado.
   *[other] { $count } jogadores tiveram o contrato encerrado: { $names }.
}
notice-contracts-action = Ver mensagens

## Support and community
support-title = Suporte e comunidade
support-subtitle = Relate bugs e sugira ideias para o TotalFoot

support-section-channels = No GitHub
support-github-title = Issues do jogo
support-github-desc = Para bugs e sugestões que precisam de acompanhamento. Cada issue fica registrada até ser resolvida.
support-open-issues = Abrir issues do jogo
support-database-title = Banco de dados
support-database-desc = Times, elencos, ligas e escudos ficam em um repositório próprio. Dados errados podem ser corrigidos por lá.
support-open-database-issues = Abrir issues do banco

support-section-types = O que você pode relatar
support-type-bug-title = Erros e travamentos
support-type-bug-desc = O que aconteceu, em qual tela ou rodada e o que você esperava. Se apareceu uma mensagem de erro, copie o texto.
support-type-feature-title = Sugestões e ideias
support-type-feature-desc = Melhorias na interface, opções táticas, base, staff, finanças ou formatos de torneio para as próximas versões.
support-type-data-title = Dados de clubes e jogadores
support-type-data-desc = Escalações, idades, posições, escudos ou ligas com informação errada ou desatualizada.

support-section-guidelines = Como fazer um bom relato
support-guide-1 = Dê um título direto, que diga o assunto. Ex.: "[Bug] Erro ao vender jogador no mercado" ou "[Sugestão] Ordenar artilheiros por time".
support-guide-2 = Explique o passo a passo para chegar no problema, a partir do menu principal ou do jogo em andamento.
support-guide-3 = Diga onde você joga: no navegador ou no executável (Linux, Windows ou macOS), e a versão do jogo (logo abaixo).
support-guide-4 = Se puder, mande um print ou grave a tela. Imagens ajudam muito a achar problemas de interface.

support-section-build = Seu jogo
support-build-details = TotalFoot { $version } ({ $platform })
support-build-hint = Copie e cole estas informações quando for relatar um problema.
support-build-copy = Copiar
support-platform-web = navegador
support-thanks = Obrigado por jogar o TotalFoot!
