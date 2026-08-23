#![allow(clippy::needless_return)]

// Biblioteca padrão do Rust:
use std::time::{Duration};

// Minha biblioteca:
mod motor; 
mod banco;
mod menu;
mod caminho;

use motor::{busca_continua_por_demanda, busca_continua_temporizada};
use banco::{
   carrega_ultimo_numero_processado, 
   salva_ultimo_numero_processado,
   };
use caminho::{computa_caminho_unchecked};
use std::fs::{OpenOptions};
use std::io::{ErrorKind};

fn main() {
   menu::executa_menu_do_programa();
}

fn execucao_de_busca_continua_ate_quantia_e_encontrada() {
   // busca a quantidade e obtem-se eles e seus metadados produzidos.
   const QUANTIA_BUSCADA: u64 = 10_000;
   let ultimo = carrega_ultimo_numero_processado().unwrap_or(1);
   let rotina = busca_continua_por_demanda;
   let (_, ultimo, _, _) = rotina(ultimo, QUANTIA_BUSCADA);

   tenta_salvar_o_numero_processado(ultimo);
}

fn execucao_de_busca_continua_por_um_determinado_tempo() {
   const PERIODO: Duration = Duration::from_secs(30);
   
   println!("Seu tempo demandado: {:?}", PERIODO);

   let parou = carrega_ultimo_numero_processado().unwrap();
   let (_, ultimo, _, _) = busca_continua_temporizada(parou, PERIODO);

   println!("O processamento parou em {}.", ultimo);
   tenta_salvar_o_numero_processado(ultimo);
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
               let pathname = computa_caminho_unchecked(extensao);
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

