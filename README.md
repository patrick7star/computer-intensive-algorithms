A proposta deste projeto é abranger vários outros que sejam bem intensivos computacionalmente. A maioria dele eu apenas tive a ideia de criar-los, alguns me inspirei no que observei.
Por enquanto ambos projetos aqui são em Rust, entretanto não há qualquer restrição a adição de demais linguagens no futuro. Alias, o tema geral dele, faz ele ser bem diverso no conceito de linguagens que podem ser aplicadas aqui.
## Buscador de Primos
Programa varre "todo" espectro do conjunto dos inteiros positivos, processando um por um, em busca de números primos -- sim, aqueles que só são divisíveis 
por 1 e por ele mesmos. Quando encontrados, podem ser gravados em disco, isso porque tal processamento consome muito CPU e memória, além de tempo. E a próxima busca
feita, seja considerando uma quantidade exata, ou período de tempo de processamento, continua exatamente de onde parou.

## Frequência de Palavras
Programa obtem a distribuições de palavras dentro de um arquivo, quero dizer, obtem todas que existem, e conta suas frequências.
