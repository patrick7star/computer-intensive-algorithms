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
   tabelas::{Coluna, Tabela}, terminal::lanca_prompt, 
   legivel::{valor_legivel, tempo_legivel as tempo}
};
// Biblioteca do Rust:
use std::fs::read_to_string;
use std::time::Duration;
use std::process::{Command};
// Meus módulos:
use super::banco::*;
#[doc(inline)]
use super::motor::{ busca_continua, busca_continua_temporizada };
use crate::{computa_caminho, motor::{Dados, A_BUSCAR}};
// Extensão do módulo.
mod tipo;
pub use tipo::*;


/** Menu para gerenciar os argumentos passados e, baseado neles, chamar as 
 ferramentas certas na execução. */
pub fn menu(argumento:Argumentos, pula_confirmacao:bool) 
{
   match argumento {
      Argumentos::Ajuda => {
         let caminho = dbg!(computa_caminho("../data/ajuda.txt"));
         let conteudo = read_to_string(caminho);
         println!("{}", conteudo.unwrap()); 

      } Argumentos::Infomarcao => 
         // mostra informações gerais do programa.
         { info_bd_binario(); },

      Argumentos::Procura => {
         // varre por uma quantia de primos.
         // obtem-se o número onde parou a última varredura.
         let ultimo = ultimo_numero_computado().unwrap();
         // busca a quantidade e obtem-se eles e seus metadados produzidos.
         let dados = busca_continua(ultimo, A_BUSCAR);
         // guarda tais dados no banco de dados.
         salvar_varredura(dados, salva_no_bd);

      } Argumentos::ProcuraTempo(t) => { 
         // varre por primos dado um determinado tempo.
         let t: u64 = t as u64;
         println!("Seu tempo demandado: {}", tempo(t, false));
         // carrega de onde parou:
         let onde_parou = ultimo_numero_computado().unwrap();
         // cria "intervalo" de computação.
         let intervalo = Duration::from_secs(t);
         // começa... e já 'captura' dados da consulta...
         let dados = busca_continua_temporizada(onde_parou, intervalo);
         // informação do termino.
         envia_notificao(&dados);
         // confirmando se deseja armazenar os dados:
         if pula_confirmacao {
            // salvando de forma direta.
            salva_no_bd(dados);
            println!("salvando... \u{2705}");
         }
         else 
            { salvar_varredura(dados, salva_no_bd); }

      } Argumentos::ProcuraQtd(q) => {
         println!("sua quantia demandada: {} primos",q);
         // último número verificado.
         let unv = ultimo_numero_computado().unwrap();
         // dados conseguidos na busca.
         let dados = busca_continua(unv, q);
         // guarda no banco de dados a varredura.
         if pula_confirmacao {
            // salva automaticamente.
            salva_no_bd(dados);
         }
         else 
            { salvar_varredura(dados, salva_no_bd); }

      } Argumentos::Backup => {
         println!(
            concat!(
               "copiando dados do banco de dados de",
               "texto para o binário."
            )
         );
         // antes de começar faz a cópia do antigo.
         realiza_backup_bd(); 
      }
   }
}

// Entrada para confirmação, retorna verdadeiro ou falso.
fn salvar_varredura(dados:Dados, funcao:fn(Dados)) -> bool {
   /* Salvo, ou não... visualizando um pouco do que foi encontrado. */
   informacao_da_varredura(&dados);
   // String contendo dados, futuramente...
   let confirmacao = lanca_prompt("\nArmazenar dados no BD[sim/não]");

   // obtendo confirmação via teclado.
   if confirmacao.trim() == "sim" { 
      // salvando no caso de "positivo".
      print!("Gravando...");
      funcao(dados);
      println!("feito.\n");
      true 

   } else if confirmacao == "não" { 
      println!("Você NÃO QUIS gravar o resultado encontrado.\n");
      false

   } else {
      println!(
         "\t\"{}\" Não é uma resposta válida, apenas [sim/não], e sim, têm 
         \r\tque ser minúsculas ambas. Tente novamente!\n", 
         confirmacao
      );
      // Relançar novamente a questão.
      salvar_varredura(dados, funcao)
   }
}

fn informacao_da_varredura(dados:&Dados) {
   let rotulos = [
      "Qtd. de primos achados",
      "Varredura de 100 feitas",
      "Onde parou"
   ];

   println!(
      "{}:{}\n{}: {}\n{}: {}", 
      rotulos[0], dados.0.len(),
      rotulos[1], dados.3,
      rotulos[2], dados.1
   );
}

pub fn info_bd_binario() {
   let primos_encontrados = coleta_todos_primos().unwrap();
   let qtd_primos:u64 = primos_encontrados.len() as u64;
   println!(
      "
      \rquantidade de primos:\t{}
      \rúltima verificação:\t{}
      ", qtd_primos,
      ultimo_numero_computado().unwrap() 
   );

   // primeiros primos. 
   let inicio = Coluna::nova(
      "inicio",
      primos_encontrados[0..30]
      .to_vec()
   );
   // primos do centro da distribuição encontrada.
   let meio = (qtd_primos / 2) as usize;
   let centro = Coluna::nova(
      "meio",
      primos_encontrados[meio-15..meio+15]
      .to_vec()
   );
   // limites:
   let f = qtd_primos as usize;
   // últimos primos.
   let fim = Coluna::nova(
      "fim",
      primos_encontrados[f-30..f]
      .to_vec()
   );
   // visualização mais estruturada.
   println!("amostra do produzido até o momento:");

   let mut tabela = Tabela::nova(true);
   tabela.adiciona(inicio);
   tabela.adiciona(centro);
   tabela.adiciona(fim);
   println!("{}", tabela);
}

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

