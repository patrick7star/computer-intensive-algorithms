use std::{
   convert::{TryInto}, thread::{spawn}, ops::{Deref}, cell::{Cell},
   sync::{Mutex, Arc}, time::{Duration, Instant}
};
use crate::motor::
 {e_primoI, Intervalo, Primos, Intervalos, Fios};



pub fn varre(intervalo: Intervalo) -> Primos {
/* Computa todos números nesta 'faixa', se ele é primo ou não. Caso seja
 * um, então será colocado no 'conjunto' com todos primos neste intervalo,
 * este que no fim será retornado. */
   let a = *intervalo.start();
   let b = * intervalo.end();
   let mut conjunto = Primos::new();

   for p in a..=b {
      if e_primoI(p) 
           { conjunto.insert(p); }
   }
   conjunto
}

/* Gera vários intervalos disjuntos, dado os limites. */
fn intervalos_de(mut i: u64, f: u64, qtd: u64) -> Intervalos {
   let mut lista = Intervalos::with_capacity(qtd as usize + 1);
   let q = (f-i) / qtd;
   let mut primeiro = false;

   // retira o último para ajuste variádo.
   for _ in 1..=qtd-1 {
      if primeiro
         { lista.push((i+1)..=(i+q)); }
      else 
         { lista.push(i..=(i+q)); primeiro = true; }
      i += q;
   }

   lista.push((i+1)..=f);
   lista
}

/* Pega o intervalo dado, faz repartições, e busca cada fatia usando da 
 * técnica de concorrência, com isso fica em média duas vezes mais veloz 
 * do que a técnica antiga. Os parâmetros são o intervalo repartido 'i',
 * e 'nt' é a quantia de threads utilizadas, mais de quartoze, o efeito é 
 * basicamente o mesmo ou menor, então modere.
 */
pub fn varredura_com_threads (i: Intervalo, nt: usize) -> Primos 
{
   // Máximo de threads que podem ser criadas utilizadas:
   assert!(nt < (i8::MAX as usize));

   let a = *i.start();
   let b = *i.end();
   let mut conjunto = Primos::with_capacity(1000);
   let mut fios = Fios::with_capacity(nt);

   // criando threads ...
   let d = nt as u64;
   for intervalo in intervalos_de(a, b, d).drain(..) {
      let fio = spawn(|| { varre(intervalo) });
      fios.push(fio);
   }

   // aguardando todas terminar ...
   for f in fios.drain(..) {
      match f.join() {
         Ok(set) => 
            { conjunto.extend(set); }
         Err(_) =>
            { panic!("não funcionou para tal 'fio'."); }
      };
   }
   conjunto
}

/* O mesmo que o intervalo_de, no entanto, ele faz com um intervalo 
 * inclusívo de 64-bits dado, e o outro parâmetro é quantas vezes
 * reparti-lô. */
pub fn divide_intervalo(i: Intervalo, qtd: usize) -> Intervalos {
   let a = *i.start();
   let b = *i.end();

   // Só reutiliza a função acima.
   intervalos_de(a, b, qtd as u64)
}




#[cfg(test)]
#[allow(non_snake_case, non_upper_case_globals)]
mod tests {
   extern crate num_cpus;

   use super::*;
   use std::time::{Instant};
   use utilitarios::tabelas::{Tabela, Coluna};

   type FioInfo = std::thread::JoinHandle<()>;

   type DadoI = Cell<InfoDeProcessamento>;
   type IdpArc = Arc<Mutex<DadoI>>;
   type IdpTerminal = Option<IdpArc>;

   use crate::motor::{BUFFER_INFO, CICLO_DE_MEDIA};
   use std::mem::{transmute};

   fn calcula_percentual(x: usize, range: Intervalo) -> f64
   {
      let fim = *range.end() as f64;
      let atual = x as f64;

      (atual / fim) * 100.0
   }

   fn realiza_registro_do_idp(atual: usize, range: Intervalo, 
     conjunto: &Primos, objeto: &mut InfoDeProcessamento) 
   {
   /* Registra, ou também faz um breve processamento, dos itens na estrutura 
    * que registra metadados do algoritmo de processamento deste primos. */
      let N: usize = CICLO_DE_MEDIA;

      if objeto.cursor >= BUFFER_INFO
      {
         // Realiza copia dos valores finais, no começo das arrays.
         for k in 0..N {
            let i = BUFFER_INFO - N + k;

            objeto.total_primos[k] = objeto.total_primos[i];
            objeto.tempo[k] = objeto.tempo[i];
         }
         objeto.cursor = N;
      }
      let valor = extrai_thread_id(current().id());
      let indice = valor % 4;
      objeto.percentual[indice] = calcula_percentual(atual, range);
      
      objeto.total_primos[objeto.cursor] = conjunto.len();
      objeto.tempo[objeto.cursor] = objeto.relogio.elapsed();

      // Move cursor de inserção.
      objeto.cursor += 1; 
   }

   use std::thread::{ThreadId, current};
   pub fn extrai_thread_id(thrd: ThreadId) -> usize
   {
      let fmt = format!("{:?}", thrd);

      /* Pipeline segue o seguinte: primeiro extrai todos caractéres da string,
       * em seguida, enumera cada um na ordem esquerda-direita -- do zero é
       * claro; continuando, converte o caractére no digito equivalente, em
       * seguida multiplica tal digito pela equivalente potência de 10 que o
       * índice obtido dá, no fim apenas soma tudo. */
      fmt.chars().filter(|c| c.is_ascii_digit())
         .enumerate().map(|(k, d)| (k as u32, d.to_digit(10).unwrap() as i32))
         .map(|(k, x)| x * 10_i32.pow(k)).sum::<i32>() as usize
   }

   pub fn varredura_com_threads_info
     (faixa: Intervalo, qtd: usize, info: IdpTerminal) -> Primos
   {
      // Máximo de threads que podem ser criadas utilizadas:
      assert!(qtd < (i8::MAX as usize));

      let (a, b) = (*faixa.start(), *faixa.end());
      let mut conjunto = Primos::with_capacity(1000);
      let mut fios = Fios::with_capacity(qtd);

      /* Divindindo a tarefa total em várias threads, para máximizar o total
       * de uso da máquina. */
      for faixa in intervalos_de(a, b, qtd as u64).drain(..) 
      {
         if let Some(ref infoarc) =  info 
         {
            let clone = Arc::clone(&infoarc);
            let thrd = spawn(move || {
               let id = std::thread::current().id();
               let id = extrai_thread_id(id);

               println!("thread[{id:?}] ==> {}", id % qtd);
               primos_faixa_com_info(faixa, clone)
            });
            fios.push(thrd);
         }
      }

      // aguardando todas terminar ...
      for f in fios.drain(..) {
         match f.join() {
            Ok(set) => 
               { conjunto.extend(set); }
            Err(_) =>
               { panic!("não funcionou para tal 'fio'."); }
         };
      }
      conjunto
   }
   fn coleta_informacao_de_idp(atual: u64, intervalo: Intervalo, set: &Primos, 
     info: &IdpArc, cronometro: &mut Instant)
   {
   /* Dado um tempo correto, desembrulha tal estrutura dos smart-pointers, 
    * então chama a função especifica que processa os dados da estrutura
    * interna IDP. O tempo de contagem é resetado para próxima marcação. */
      if cronometro.elapsed() > InfoDeProcessamento::LIMITE 
      {
         let mutex = info.deref();  // O mesmo que *info.
         if let Ok(mut handle) = mutex.lock() {
            let dt = handle.get_mut();

            realiza_registro_do_idp
               (atual.try_into().unwrap(), intervalo, set, dt); 
         }
         // Reseta a contagem ...
         *cronometro = Instant::now();
      }
   }

   fn primos_faixa_com_info(faixa: Intervalo, info: IdpArc) -> Primos {
   /* Computa todos números nesta 'faixa', se ele é primo ou não. Caso seja
    * um, então será colocado no 'conjunto' com todos primos neste intervalo,
    * este que no fim será retornado. */
      let (a, b) = (*faixa.start(), *faixa.end());
      let mut conjunto = Primos::new();
      // Tempo necessário para realizar novo registro.
      let mut cronometro = Instant::now();

      for numero in a..=b {
         if e_primoI(numero) 
         { 
            // Adiciona o número se ele provar ser um primo.
            conjunto.insert(numero); 
            // Começando a registrar dados, apenas quando achar um primo novo.
            coleta_informacao_de_idp
              (numero, a..=b, &conjunto, &info, &mut cronometro);
         }
      }
      conjunto
   }

   #[test]
   fn IntervalosDe() {
      for i in intervalos_de(2, 1000, 4) {
         println!("{:#?}", i);
      }
      print!("\n");
      for i in intervalos_de(100, 1000, 6) {
         println!("{:#?}", i);
      }
      // avaliação manual.
      assert!(true);
   }

   #[test]
   fn ComparacaoVelocidades() {
      let cronometro = Instant::now();
      let total: u64 = 27_000;

      let l1 = varre(2..=total);
      let t1 = dbg!(cronometro.elapsed());
      // reutilizando mesmo objeto.
      let l2 = varredura_com_threads(2..=total, 7);
      let t2 = cronometro.elapsed() - t1;

      // mesmos resultados:
      assert_eq!(l1, l2);
      assert_eq!(l1.len(), l2.len());
      // um terço do tempo ao menos.
      let razao = t1.as_secs_f32() / t2.as_secs_f32();
      assert!(dbg!(razao) >= 1.0)
   }

   #[test]
   fn aumentoDeThreads() {
      // arrays para as colunas:
      let mut razoes: Vec<f32> = Vec::with_capacity(20);
      let mut n_threads: Vec<usize> = Vec::with_capacity(20);
      let cronometro = Instant::now();

      let total: u64 = 15_000;
      let _l = varre(2..=total);
      let t = cronometro.elapsed();
      let T = t;
      // Último fator encontrado, 
      let mut ratio: f32 = 1.0;

      razoes.push(1.0);
      n_threads.push(1);

      for qtd_de_threads in 2..=50 {
         let _l = varredura_com_threads(2..=total, qtd_de_threads);
         let T = cronometro.elapsed() - T;
         let nR = t.as_secs_f32() / T.as_secs_f32();
         let vP = (nR - ratio) / ratio;

         ratio = nR;
         // Quantas vezes é maior o tempo para cada quantia de threads.
         println!("Variação em relação ao anterior: {:+<3.1}%", vP * 100.0);
         razoes.push(nR);
         n_threads.push(qtd_de_threads);
      }

      // visualizando informação.
      let fios = Coluna::nova("qtd. de threads", n_threads);
      let eficiencia = Coluna::nova("eficiência", razoes);
      let mut tabela = Tabela::nova(true);

      tabela.adiciona(fios);
      tabela.adiciona(eficiencia);
      println!("{}", tabela);

      // avaliação manual:
      assert!(true);
   }

   #[test]
   fn verificacao_do_consumo_de_cpu() {
      let faixa = 1_000..=6_000_000;
      let n: usize = num_cpus::get();
      let m = num_cpus::get_physical();

      println!
         ("Processamento usando {} threads | {} threads físicas.", n, m);
      let _ = varredura_com_threads(faixa, n);
   }

   fn fio_de_visualizacao(obj: IdpArc) ->  FioInfo
   {
      const T: u64 = 1007;
      static PAUSA: Duration = Duration::from_millis(T);

      spawn( move || { loop {
         let mutex = obj.deref();

         if let Ok(mut guardiao) = mutex.lock()
            { println!("{:?}", guardiao.get_mut()); }

         drop(mutex);
         std::thread::sleep(PAUSA);
      }})
   }

   #[test]
   fn visualizando_a_info_durante_o_processamento()
   {
      let faixa = 12_000_000..=15_000_000;
      let A = InfoDeProcessamento::nova();
      let mut B = Arc::new(Mutex::new(Cell::new(A)));

      // Thread compartinhando informação, pra visualização do progresso.
      fio_de_visualizacao(Arc::clone(&mut B));
      let result = varredura_com_threads_info(faixa, 4, Some(B));

      println!("\nForam encontrados {} primos.\n", result.len());
   }
}
