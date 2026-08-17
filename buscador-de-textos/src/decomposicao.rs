use std::io::{Read, self};
use std::collections::{HashMap, VecDeque};
// Módulos do próprio projeto:
use crate::progresso::{InfoProgresso};

type Frequencia = HashMap<String, usize>;
pub type Linhas = Vec<String>;
type FilaTokens<'e> = VecDeque<&'e str>;

/** Computa todas palavras do streaming de texto dado, e computa a frequência
 * com que eles aparecem ao longo do arquivo. */
pub fn extrai_frequencia(stream:&mut dyn Read, info: *mut InfoProgresso) 
  -> Frequencia
{
   let mut input = reparte_em_linhas(stream, info).unwrap();
   let mut output = Frequencia::new();

   if !info.is_null()
      { unsafe { *info += input.len(); } }

   for line in input.drain(..)
   {
      for token in decompositor_de_strings_em_palavras(&line, info).drain(..)
      {
         let chave =  apara_restos_das_pontas(token).to_lowercase();

         if output.contains_key(&chave)
            { *output.get_mut(&chave).unwrap() += 1; }
         else
            { output.insert(chave.to_string(), 1); }
         if !info.is_null() {unsafe { *info += 1; }}
      }
   }
   output
}

pub fn reparte_em_linhas(stream:&mut dyn Read, progress: *mut InfoProgresso) 
  -> io::Result<Linhas>
{
   let mut buffer = String::new();
   let _= stream.read_to_string(&mut buffer)?;
   const TAB: &str = "\r\n";
   let mut output = Vec::<String>::new();
   let divisoes = buffer.as_str().split(TAB);

   if !progress.is_null() { unsafe {
      *progress += divisoes.clone().count();
      (*progress).mostra();
   }}

   for item in divisoes {
      let antes = output.len();

      if !item.is_empty()
         { output.push(item.to_string()); }
      if !progress.is_null() { unsafe {
         if antes > output.len()
            { *progress += antes - output.len(); }
      }}
   }
   Ok(output)
}

fn decompositor_de_strings_em_palavras<'a>
  (entrada: &'a str, info: *mut InfoProgresso) -> FilaTokens<'a>
{
   let mut output = FilaTokens::new();
   const SEPARADORES: &str = ":=\\/_.,<>{}()[]-#\"$&@%";
   let mut contagem: usize;
   let reparticoes = entrada.split_whitespace();
   let quantia = reparticoes.count();
   let qtd_iteracoes_principais = quantia + SEPARADORES.len();

   if !info.is_null()
      {unsafe { (*info).mostra(); *info += qtd_iteracoes_principais; }}

   // Apenas espaços em brancos ...
   for token in entrada.split_whitespace()
   {
      output.push_back(token);

      if !info.is_null()
         { unsafe { *info += 1; (*info).mostra(); } }
   }

   // Levando em conta outros separadores ...
   for separador in SEPARADORES.chars() 
   {
      contagem = output.len();
      
      if !info.is_null()
         { unsafe { *info += contagem; }}

      while contagem > 0 {
         if let Some(result) = output.pop_front()
         {
            for token in result.split(separador)
               { output.push_back(token); }
         }
         contagem -= 1;

         if !info.is_null()
            { unsafe { *info += 1; (*info).mostra(); } }
      }
   }
   output
}

fn apara_restos_das_pontas<'x>(entrada: &'x str) -> &'x str
{
   entrada.trim_end_matches(']').trim_start_matches('[')
   .trim_end_matches(')').trim_start_matches('(')
   .trim_end_matches('}').trim_start_matches('{')
   .trim_start_matches("“").trim_end_matches("”")
   .trim_start_matches("'").trim_end_matches("'")
   .trim_end_matches(".”")
   .trim_end_matches('?').trim_start_matches('?')
   .trim_end_matches('.').trim_start_matches('.')
   .trim_end_matches(',').trim_start_matches(',')
   .trim_end_matches(';').trim_start_matches(';')
   .trim_end_matches('!').trim_start_matches('!')
   .trim_end_matches('*').trim_start_matches('*')
   .trim_end_matches('|').trim_start_matches('|')
   .trim_end()
}

