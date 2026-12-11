# Not in the game: the toasts (crates/app/src/notices.rs)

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

