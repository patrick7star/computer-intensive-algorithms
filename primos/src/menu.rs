/*! 
 Mesmo o programa sendo um executável, se algum dia tiver alguma utilidade 
 para outro, então pode servir como uma biblioteca, com todas suas funções 
 usadas internamentes compartilhadas aqui.

 # Na biblioteca: 
 * Aqui são guardados todo o ferramental do programa. 

 * O motor de buscas dos números primos; 

 * As funções que carregam os dados produzidos
   e armazenam no banco de dados. `utilitarios` de

 * bibliotecas externas que são utilizados no 
   programa e, também ferramentas criadas, originalmente,
   para o próprio programa.
*/

// Biblioteca externa:
extern crate utilitarios;

use utilitarios::{
   legivel::{valor_legivel, string_to_duration}
};
// Biblioteca do Rust:
use std::{
   fs::{OpenOptions}, time::{Duration}, process::{Command}, 
   env::{args}, io::{ErrorKind}
};
// Meus módulos:
use crate::{
   caminho::{computa_caminho_unchecked as computa_caminho}, 
   motor::{Dados, busca_continua_por_demanda, busca_continua_temporizada}, 
   banco::{salva_ultimo_numero_processado, carrega_ultimo_numero_processado}
};

pub fn executa_menu_do_programa() 
{
   let mut iteracao = args().skip(1);
   let opcaostr = iteracao.next();
   let valorstr = iteracao.next();
   let opcao = opcaostr.unwrap();

   if opcao == "--quantia" && valorstr.is_some()
   {
      const PADRAO: u64 = 2000;

      if let Some(string) = valorstr {
         if let Ok(value) = u64::from_str_radix(&string, 10)
            { execucao_por_busca_deterministica(value); }
         else { 
            println!(
               "Algum problema na interpretação do número, portanto o padrão 
               \r {PADRAO:?} foi escolhido."
            );
            execucao_por_busca_deterministica(PADRAO); 
         }
      }
   } 
   else if opcao == "--temporizado" && valorstr.is_some()
   {
      const PADRAO: Duration = Duration::from_secs(30);

      if let Some(string) = valorstr {
         if let Some(value) = string_to_duration(&string)
            { execucao_de_busca_temporizada(value); }
         else { 
            println!(
               "Algum problema na interpretação do tempo, portanto o padrão 
               \r {PADRAO:?} foi escolhido."
            );
            execucao_de_busca_temporizada(PADRAO); 
         }
      }
   } else if opcao == "--info"
      { mostra_estado_do_processamento_ate_o_momento(); }
}

fn mostra_estado_do_processamento_ate_o_momento()
{
   let valor = carrega_ultimo_numero_processado().unwrap();
   let valor = valor as usize;
   let grandeza = utilitarios::legivel::valor_legivel(valor);

   println!("O processamento até agora está em {}({}).", valor, grandeza);
}


fn execucao_por_busca_deterministica(quantia: u64) 
{
   // busca a quantidade e obtem-se eles e seus metadados produzidos.
   #[allow(non_snake_case)]
   let QUANTIA_BUSCADA: u64 = quantia;
   let ultimo = carrega_ultimo_numero_processado().unwrap_or(1);
   let rotina = busca_continua_por_demanda;
   let (_, ultimo, _, _) = rotina(ultimo, QUANTIA_BUSCADA);

   tenta_salvar_o_numero_processado(ultimo);
}

fn execucao_de_busca_temporizada(tempo: Duration) 
{
   #[allow(non_snake_case)]
   let PERIODO: Duration = tempo;
   
   println!("Seu tempo demandado: {:?}", PERIODO);

   let parou = carrega_ultimo_numero_processado().unwrap();
   let (_, ultimo, _, _) = busca_continua_temporizada(parou, PERIODO);

   println!("O processamento parou em {}.", ultimo);
   tenta_salvar_o_numero_processado(ultimo);
}

#[allow(unused)]
fn envia_notificao(dados:&Dados) {
   let mensagem:String = format!(
      "Achou {} primos, e o último número verificado foi {}",
      valor_legivel(dados.0.len()), dados.1
   );
   // executando comando ...
   Command::new("notify-send")
   .arg("--icon=dialog-apply")
   .arg(mensagem.as_str())
   .spawn()
   .unwrap();
}

fn tenta_salvar_o_numero_processado(numero: u64)
{
   match salva_ultimo_numero_processado(numero)
   {
      Err(lancado) => 
      {
         match lancado.kind() 
         {
            ErrorKind::NotFound => {
               let extensao = "data/onde-parou.dat";
               let pathname = computa_caminho(extensao);
               let _= OpenOptions::new()
                     .create(true)
                     .truncate(true)
                     .write(true)
                     .open(pathname).unwrap();
            }
            _=>
               { eprintln!("[Error]({lancado})"); }
         }
      } 
      Ok(_) => { println!("Bem sucedido."); }
   }
}

#[cfg(test)]
mod tests {
   extern crate libc;

   #[test]
   fn execucao_da_funcao_args_to_argv() {
      let (lista, total) = super::args_to_argv();
   }

   #[test]
   fn impressao_do_output_de_args_to_argv() {
      let (lista, total) = super::args_to_argv();
   
      println!("\nImpressão do que foi passado:");

      for k in 1..=total { unsafe { 
         let pointer = *lista.wrapping_add(k - 1);
         libc::puts(pointer);  
      }}
   }
}
