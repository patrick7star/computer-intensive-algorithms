/* Refatoração: os enumeradores e funções ou métodos referentes a eles 
 * serão deslocados para aqui. */

use std::str::FromStr;
use std::time::Duration;
use std::fmt::Error;

// argumentos comuns ao executar o programa.
#[derive(Debug)]
pub enum Argumentos {
   // querendo a info sobre todo banco de dados.
   Infomarcao,
   // fazer uma varredura padrão(qtd. já determinada).
   Procura,
   // faz varredura por dado tempo demandado.
   ProcuraTempo(f32),
   // faz varredura por dada quantia demandada.
   ProcuraQtd(u64),
   // 'arm' para futuro backup, hoje apenas cópia para novo BD.
   Backup,
   // ajuda, info de como o programa funciona.
   Ajuda,
}

/* String, que contém caractéres, porém não apenas eles, deve ter uma 
 * contagem correta. */
fn n_caracteres(string: &str, n: usize) -> bool {
   string.chars()
   .filter(|c| c.is_alphabetic())
   .count() == n
}

/* Verifica se a string têm uma parte númerica representando o tempo 
 * demandado, e, se tem um peso válido, ou seja, uma slice-string valuando 
 * aquela parte númerica num total de segundos. */
fn argumento_valido(arg: &str) -> bool {
   let tem_acronimo = {
      arg.contains("minuto") && n_caracteres(arg, 6)  ||
      arg.contains("hora") && n_caracteres(arg, 4) || 
      arg.contains("segundo") && n_caracteres(arg, 7) ||
      arg.contains('m') && n_caracteres(arg, 1) ||
      arg.contains('s') && n_caracteres(arg, 1) ||
      arg.contains('h') && n_caracteres(arg, 1) ||
      arg.contains("minutos") && n_caracteres(arg, 7)  ||
      arg.contains("horas") && n_caracteres(arg, 5) || 
      arg.contains("segundos") && n_caracteres(arg, 8) ||
      arg.contains("min") && n_caracteres(arg, 3) ||
      arg.contains("seg") && n_caracteres(arg, 3)
   };
   
   // parte do presuposto que não.
   let tem_parte_numerica = {
      arg.chars()
      .filter(char::is_ascii_digit)
      .count() >= 1
   };

   tem_parte_numerica && tem_acronimo
}

/// Parte do pressuposto de apenas números.
fn apenas_numerica(arg:&str) -> bool {
   for alg in arg.chars() {
      if !alg.is_ascii_digit() {
         return false;
      }
   }
   // se chega até aqui é numérica a string.
   return true;
}

/** Retorna um tipo de enum mais adequado para os dados argumentos 
 * passados. */
#[allow(clippy::suspicious_else_formatting)]
pub fn transforma(argumentos:&Vec<String>) -> Argumentos {
   let total = argumentos.len();

   /* Se nenhum argumento for cedido, mostrar opção 'ajuda'.
    * incompleta, retorna pedido de ajuda. */
   if total == 1 
      { Argumentos::Ajuda } 
   else if total == 2 {
      let opcao = argumentos[1].clone();
      // um argumento em terminal(apenas opção).
      if opcao == "info" 
         { Argumentos::Infomarcao }
      else if opcao == "procura" 
         { Argumentos::Procura }
      else if opcao == "ajuda" 
         { Argumentos::Ajuda }
      // continuação das opções "públicas".
      else if opcao == "backup"
         { Argumentos::Backup }
      else 
         { Argumentos::Ajuda }

   } else if total == 3 {
      let opcao = &argumentos[1];
      let arg = &argumentos[2];
      // proposições:
      let texto_de_tempo = argumento_valido(arg.as_str());
      let valor_numerico = apenas_numerica(arg.as_str());

      // Dois argumentos(opção + argumento):
      if opcao == "tempo" && texto_de_tempo {
         let valor = argumento_em_tempo(arg.as_str()).unwrap();
         Argumentos::ProcuraTempo(valor.as_secs_f32())
      } else if opcao == "quantia" && valor_numerico {
         let valor:u64 = arg.parse().unwrap();
         Argumentos::ProcuraQtd(valor)
      } else 
         { Argumentos::Ajuda }

   } else { 
      // três ou mais argumentos, ainda não implementado...
      println!("só um argumento permitido por vez!");
      Argumentos::Ajuda
   }
}

/// Partindo do presuposto que está neste formato...
#[allow(clippy::suspicious_else_formatting)]
fn argumento_em_tempo(string:&str) -> Result<Duration, Error> {
   let e_hora = {
      string.contains('h') ||
      string.contains("hora")
   };
   let e_minuto = {
      string.contains("min") ||
      string.contains('m') ||
      string.contains("minuto")
   };
   
   // que tipo é o valor.
   let tipo:&str = {
      if e_hora 
         { "h" }
      else if e_minuto 
         { "m" }
      else 
         { "s" }
   };
   
   // extraindo parte numérica...
   let numero = match string.find(tipo) {
      Some(p) => string.get(0..p).unwrap(),
      None => 
         { return Err(Error); }
   };
   
   // convertendo para floating...
   let tempo:f32 = f32::from_str(numero).unwrap();
   
   // retorno mutiplicado pelo peso adequado.
   if e_minuto {
      // converte minutos em segundos.
      Ok(Duration::from_secs_f32(60.0 * tempo))
   } else if e_hora {
      // converte horas em segundos.
      Ok(Duration::from_secs_f32(3600.0 * tempo))
   } else 
      { Ok(Duration::from_secs_f32(tempo)) }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   #[allow(non_snake_case)]
   fn ArgumentoValido() {
      // horas:
      assert!(argumento_valido("12h"));
      assert!(argumento_valido("12horas"));
      // minutos:
      assert!(argumento_valido("3minutos"));
      assert!(argumento_valido("24min"));
      assert!(argumento_valido("42m"));
      // segundos:
      assert!(argumento_valido("57s"));
      assert!(argumento_valido("99seg"));
      assert!(argumento_valido("18segundos"));
      // versões no singular:
      assert!(argumento_valido("1hora"));
      assert!(argumento_valido("1minuto"));
      assert!(argumento_valido("1segundo"));
      // inválidos:
      assert!(!argumento_valido("1hr"));
      assert!(!argumento_valido("1hour"));
      assert!(!argumento_valido("24dias"));
      assert!(!argumento_valido("4meses"));
      assert!(!argumento_valido("28segs"));
      assert!(!argumento_valido("37mins"));
   }
}
