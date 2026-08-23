/*! Tem todos lógica de processamentos dos números primos; se é ou não é 
 * um, buscar baseado em determinado tempo de processamento, ou dado uma 
 * quantia inicial demandada. Contém também partes para compilação de 
 * informação sobre determinado estado de processamento.
 */

// Extensão do módulo:
mod constantes;
mod tredi;
mod algoritmo;

// Bibliotecas externas:
use utilitarios::{progresso::{ProgressoComando}, legivel::{valor_legivel}};
// Biblioteca padrão do Rust.
use std::time::{Instant, Duration};
// Subindo todas features dos submódulos para cá.
use tredi::{varre};
// pub use paraleliza::*;
pub use algoritmo::*;
pub use constantes::*;


/** Retorna uma tupla contendo o último número verificado todos os dados 
  * processados da varredura por números primos de um valor 'inicial' até 
  * que acha-se uma qunantia 'qtd' demandada. 
  */
pub fn busca_continua_por_demanda(inicio: u64, qtd: u64) -> Dados {
    let mut lista: Vec<u64> = Vec::new();
    // fim e ínicio de cada busca realizada.
    let (mut i, mut f):(u64, u64) = (inicio, inicio + qtd);
    // contador de buscas realizadas.
    let mut buscas:u64 = 0;
    // barra de progresso.
    let mut barra = PP::cria(qtd as usize);

    // info_progresso_ii(&mut barra, 0, inicio);
    progresso_do_buscador_quantizado(&mut barra, 0, inicio);

    // tempo decorrido durante computagem...
    let tempo = Instant::now();

    while (lista.len() as u64) < qtd {
      // adiciona os primos achados.
      lista.extend(varre(i..=f));

      // barra de progresso.
      let tamanho = lista.len();
      let ultimo_primo = lista[tamanho-1];

      // info_progresso_ii(&mut barra, tamanho, ultimo_primo);
      progresso_do_buscador_quantizado(&mut barra, tamanho, ultimo_primo);

      buscas += 1;  //contabilizando mais uma busca.
      // verificação intermediaria para interrupção.
      if (tamanho as u64) >= qtd { break; }
      /* buscando mais cem números.
       * e o novo ínicio é o antigo fim. */
      i = f; f += 100;
    }

    /* o retorno de dados é organizado do seguinte modo:
     * 1º) A lista de primos encontrados durante a busca.
     * 2º) O último valor verificado durante todo o processo.
     * 3º) O tempo que levado em milisegundos para realizar a total da 
     *     quantia demandada inicialmente.
     * 4º) A quantia de buscas feitas, com raios de 100 números. 
     */
    (lista, f, tempo.elapsed().as_secs(), buscas)
}

/** Faz busca levando em consideração o tempo não uma quantia demandada. */
pub fn busca_continua_temporizada(inicio: u64, tempo: Duration) -> Dados 
{
    let mut lista = Vec::<u64>::new();
    // fim e ínicio de cada busca realizada.
    let (mut i, mut f): (u64, u64) = (inicio, inicio + 100);
    // contador de buscas realizadas.
    let mut buscas: u64 = 0;
    let mut ultimo_primo: u64;
    // tempo decorrido durante computagem...
    let contador = Instant::now();
    // barra de progresso, é já têm um temporizador próprio.
    let ritmo = Duration::from_secs_f32(0.500);
    let mut barra = PT::cria(tempo.as_secs() as usize, ritmo);

    loop {
      // Anexando primos encontrados ...
      lista.extend(varre(i..=f));

      let n = lista.len();
      let indice = n - 1;

      // Mostra o progresso da varredura...
      ultimo_primo = lista[indice];
      progresso_temporizado(&mut barra, ultimo_primo, f);
      barra += contador.elapsed().as_secs() as usize;
      //Contabilizando mais uma busca.
      buscas += 1; 

      // Se batido o tempo, para o laço infinito.
      if contador.elapsed() > tempo { break; }
      // Buscando mais cem números. e o novo ínicio é o antigo fim.
      i = f;  f += 100;
    }
    // Última linha para mostrar a impressão completa e com quebra-de-linha.
    progresso_temporizado(&mut barra, ultimo_primo, f);

    let decorrido = { contador.elapsed() / (buscas as u32) };
    /* O retorno de dados é organizado do seguinte modo:
     *
     *   1º. A lista de primos encontrados durante a busca.
     *   2º. O último valor verificado durnate todo o processo.
     *   3º. o tempo que levado em milisegundos para realizar
     *       a total da quantia demandada inicialmente.
     *   3º. O tempo médio para achar todo o lote de primos demandado a cada
     *       ciclo de busca.
     *   4º. A quantia de buscas feitas, com raios de 100 números. 
     */
    (lista, f, decorrido.as_millis() as u64, buscas)
}

fn progresso_do_buscador_quantizado(barra:&mut PP, atual: usize, primo:u64) 
{
/* Outro info progresso. A barra embrulhada com o primo na frente. */
   // Atualiza valor.
   *barra += atual;

   // match barra.imprime() {
   if let Some(bpp) = barra.imprime() 
   {
      if barra.terminado()
         { println!("\r{1}(primo) {0}", bpp, primo); }
      else 
         { print!("\r{1}(primo) {0}", bpp, primo); }
   }
}

fn progresso_temporizado(timer: &mut PT, primo: u64, numero: u64)
{
   let grandeza: String;
   let num: usize;

   if let Some(fmt) = timer.imprime() {
      num = numero as usize;
      grandeza = valor_legivel(num);

      if timer.terminado()
         { print!("\r{}(primo) | {}(inteiro)\t{}", primo, grandeza, fmt); }
      else
         { print!("\r{}(primo) | {}(inteiro)\t{}", primo, grandeza, fmt); }
   }
}
