mod progresso;
mod dicioglobal;
mod decomposicao;

use std::io::{self, Error, ErrorKind};
use std::collections::{HashMap, HashSet};
use std::fs::{File};
use std::path::{Path, PathBuf};
use std::env::{args as Arguments};
use std::ptr::{null_mut};
// Módulos deste projeto:
use dicioglobal::carrega_dicionario_anglofono;
use decomposicao::extrai_frequencia;

type Frequencia = HashMap<String, usize>;


fn processa_do_arquivo_especifico(arquivo: &Path) -> io::Result<()>
{
   let pathname = Path::new(&arquivo);
   let out: HashMap<String, usize>;
   let kind = ErrorKind::NotFound;
   let msgerror = "arquivo inexistente!";

   if !pathname.exists()
      { return Err(Error::new(kind, msgerror)); }

   println!("\nCaminho escolhido: {}", pathname.display());
   out = distribuicao_de_palavras(pathname);
   println!("{:?}", out);
   Ok(())
}

fn main() -> io::Result<()> {
   if Arguments().len() == 0
      { return Err(Error::new(ErrorKind::NotFound, "sem argumentos!")); }
      
   for (k,caminho) in Arguments().skip(1).map(|arg| PathBuf::from(&arg)).enumerate()
   { 
      println!("{}ª '{}'", k + 1, caminho.display());
      let _= processa_do_arquivo_especifico(&caminho); 
   }
   Ok(())
}

pub fn distribuicao_de_palavras(caminho: &Path) -> Frequencia
{
   let mut output: Frequencia;
   let dicionario: &'static HashSet<String>;
   // Lista para futura remoção.
   let mut exclusao = HashSet::<String>::new();

   output = distribuicao_das_palavras_de_um_arquivo(caminho).unwrap();
   dicionario = carrega_dicionario_anglofono().unwrap(); 
   // Verifica se os tokens repartidos e compartilhados correspondem a palavras
   // reais no dicionário carregado.
   output = validacao_da_palavras_colhidas(output, dicionario, &mut exclusao);
   // Os tokens obtidos no filtro anterior, aqui são removidos. A função 
   // toma o mapa, processa-o, então o retorna.
   remocao_de_nao_validados(exclusao, output)
}

/** Computa as palavras dentro do caminho para o arquivo dado, além das suas
 * ocorrências dentro do arquivo. */
fn distribuicao_das_palavras_de_um_arquivo(caminho: &Path)
  -> io::Result<Frequencia>
{
   let mut arquivo = File::open(caminho)?;

   Ok(extrai_frequencia(&mut arquivo, null_mut()))
}

fn remocao_de_nao_validados
  (mut lista: HashSet<String>, entrada: Frequencia) -> Frequencia
{
   let mut output = entrada; 

   for item in lista.drain()
      { output.remove(&item); }

   // Remove padrão em branco, que tem alta frequência por causa das divisões.
   output.remove("");
   // Retornando objeto depois do filtro aplicado.
   output
}

fn validacao_da_palavras_colhidas
  (input: Frequencia, dicionario: &HashSet<String>, 
   exclusao: &mut HashSet<String>
  ) -> Frequencia
{
   let output = input;

   for (chave, _) in output.iter()
   {
      let mut encontrada = false;

      for palavra in dicionario.iter() 
      {
         if chave.contains(palavra)
            { encontrada = true; break; }
      }

      if !encontrada 
         { exclusao.insert(chave.to_string()); }
   }
   // Devolve dado processado.
   output
}


#[cfg(test)]
mod tests {
   use super::{
      dicioglobal::carrega_dicionario_anglofono,
      distribuicao_das_palavras_de_um_arquivo,
      remocao_de_nao_validados,
      // Biblioteca padrão(importado acima):
      Path, HashSet, PathBuf, Arguments
   };

   #[test]
   fn verificacao_dos_argumentos_e_formacao_de_caminhos()
   {
      for arg in Arguments().map(|item| PathBuf::from(item))
         { println!("{}", arg.display()); }
   }

   // Somente funcionam na máquina do DEV por enquanto.
   const EXEMPLOS: [&str; 3] = [
      "Documents/documentações/tutoriais/Makefile Tutorial By Example.html",
      "Desktop/Harvard-and-the-Making-of-the-Unabomber-The-Atlantic.txt",
      // Dicionário da língua inglesa:
      "Documents/códigos/english3.txt",
   ];
   #[test]
   fn remocao_das_strings_vazias() {
      const BASE: &str = env!("HOMEPATH");
      let pathname = Path::new(BASE).join(EXEMPLOS[0]);
      let motor = distribuicao_das_palavras_de_um_arquivo;
      let mut output = motor(&pathname).unwrap();
      let total = output.len();

      println!("Quantidade antes: {}", output.len());
      println!("ESPAÇOS EM BRANCO: {}", output[""]);
      output = remocao_de_nao_validados(HashSet::new(), output);
      println!("{:?}\n\nForam contabilizada {} palavras.", output, total);
   }

   #[test]
   fn computando_distribuicao_para_arquivo_html() {
      const BASE: &str = env!("HOMEPATH");
      let pathname = Path::new(BASE).join(EXEMPLOS[0]);
      let motor = distribuicao_das_palavras_de_um_arquivo;
      let output = motor(&pathname).unwrap();
      let total = output.len();

      println!("{:?}\n\nForam contabilizada {} palavras.", output, total);
   }

   #[test]
   fn carregamento_das_palavras_do_dicionario() {
      let output = carrega_dicionario_anglofono().unwrap();
      let amount = output.len();

      println!("{:?}\n\nTotal de palavras: {}", output, amount);
   }
}
