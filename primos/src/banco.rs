/*! 
 Alternativa ao banco de dados existente que guarda a informação de forma 
 seriada, porém em binário.
*/

// Biblioteca padrão do Rust:
use std::io::{self, Write, Read};
use std::fs::{OpenOptions,};
// Resto do módulo:
use crate::caminho::{computa_caminho};


pub fn salva_ultimo_numero_processado(numero: u64) 
  -> io::Result<()>
{
// Salva o último número processado de forma permanente para próxima 
// execução do programa.
   let data = numero.to_le_bytes();
   let caminho = computa_caminho("data/onde-parou.dat")?;
   let mut stream = OpenOptions::new().write(true).open(caminho)?;

   stream.write(&data[..])?;
   Ok(())
}

pub fn carrega_ultimo_numero_processado() -> io::Result<u64>
{
// Carrega o último número processado na execução anterior.
   const N: usize = size_of::<u64>();
   let caminho = computa_caminho("data/onde-parou.dat")?;
   let mut stream = OpenOptions::new().read(true).open(caminho)?;
   let mut buffer: [u8; N] = [0; N];

   stream.read(&mut buffer[..])?;
   Ok(u64::from_le_bytes(buffer))
}

#[cfg(test)]
mod tests {
   extern crate utilitarios;

   use super::*;
   use std::fs::{remove_file};
   use std::path::Path;
   use std::process::Command;
   use utilitarios::progresso::{ProgressoPercentual};
   
   fn zerando_bd() {
      match remove_file(Path::new(NOME_BD)) {
         Ok(_) => { println!("removido com sucesso."); },
         Err(_) => { println!("o arquivo não existe."); }
      };
      println!("criando um novo.. feito");
      Command::new("touch banco_de_dados.dat")
      .spawn()
      .unwrap();
      println!("todo BD foi deletado com sucesso..");
   }

   #[test]
   #[ignore]
   fn registrando_no_banco() {
      // deleta todo banco de dados primeiramente...
      zerando_bd();
      let array = vec![389, 519, 100, 6261];
      let dados = (array, 1, 2, 3);
      salva_no_bd(dados);
      let array = vec![9, 99, 999, 9999];
      let dados = (array, 99_998, 15_000, 5_000);
      salva_no_bd(dados);
      let array = vec![8, 5, 10, 62];
      let dados = (array, 4, 5, 6);
      salva_no_bd(dados);
      let array = vec![19, 17, 11, 12];
      let dados = (array, 7, 8, 9);
      salva_no_bd(dados);
      assert!(true);
   }

   #[test]
   #[ignore]
   fn lendo_todas_insercoes_no_bd() {
      println!("a númeração das inserções não segue a ordem gravada:");
      match carrega_bd() {
         Ok(dados) => {
            for (i, insercao) in dados.values().enumerate() {
               println!("--- --- inserção({}) --- ---", i+1);
               println!("array:{:?}\nunv={}\nttc={}\nqb={}\n", 
                  insercao.0, insercao.1, 
                  insercao.2, insercao.3 
               );
            }
            let backup = dados.get(&1).unwrap();
            assert_eq!(
               *backup, 
               (vec![389,519,100,6261], 1, 2, 3)
            );
         },
         Err(_) => { assert!(false); }
      }
   }


   #[test]
   #[ignore]
   fn coletando_todos_primos_inseridos() {
      match coleta_todos_primos() {
         Some(primos) => {
            println!("primos: {:?}", primos);
            assert_eq!(primos.len(), 4*4)
         },
         None => assert!(false)
      };
   }

   #[test]
   #[ignore]
   fn verificando_ultimo_numero_computado_inserido() {
      match ultimo_numero_computado() {
         Some(numero) => assert_eq!(7, numero),
         None => assert!(false)
      };
   }

   #[test]
   #[ignore]
   fn testando_multiplas_insercoes() {
      // limpando dados já colocados.
      zerando_bd();
      // inserindo 1000 dados redundantes.
      for _ in 1..=5_000 {
         let dados = (
            vec![9, 99, 999, 9_999, 99_999, 999_999],
            10, 20, 30
         );
         salva_no_bd(dados);
      }
      // carregando dados_novamentes.
      let dados = carrega_bd().unwrap();
      assert!(dados.len() == 5_000);
   }

   #[test]
   #[ignore]
   fn multiplas_insercoes_com_volumes_grandes_de_dados() {
      let mut bp = ProgressoPercentual::cria(5000);
      // limpando dados já colocados.
      zerando_bd();

      // inserindo 1000 dados redundantes.
      for _ in 1u64..=5_000u64 {
         let dados = ([23; 1_000].to_vec(), 10, 200, 3000);
         salva_no_bd(dados);
         // let bp = ProgressoPercentual::cria(p, 5000);
         // print!("\r{}", bp); 
         bp.imprime();
         // drop(bp);
      }
      // carregando dados_novamentes.
      let dados = carrega_bd().unwrap();
      assert!(dados.len() == 5_000);
   }
   
   #[test]
   #[ignore]
   fn lendo_insercoes_em_serie() {
      match carrega_bd() {
         Ok(tabela) => {
            for chave in tabela.keys() {
               let dado = tabela
               .get(chave)
               .unwrap();
               println!(
                  "\n\r{}ª inserção:
                  \rtp := {}
                  \runv := {}
                  \rttc := {}
                  \rqb100 := {}", 
                  *chave, 
                  dado.0.len(),
                  dado.1,
                  dado.2,
                  dado.3
               ); 
            }
         },
         Err(_) => (),
      };
      assert!(true);
   }
}
