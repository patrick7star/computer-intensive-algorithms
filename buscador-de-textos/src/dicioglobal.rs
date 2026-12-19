use std::io::{Read, self};
use std::collections::{HashSet};
use std::fs::{File};
use std::path::{Path, PathBuf};
// Módulos do próprio projeto:
use crate::decomposicao::{reparte_em_linhas, Linhas};
use crate::progresso::{InfoProgresso};

// Traz para o escopo global, assim não é preciso carregar sucessivamentes 
// tal estrutura do arquivo.
static mut OUTPUT: Option<HashSet<String>> = None;


pub fn carrega_dicionario_anglofono()
  -> io::Result<&'static HashSet<String>>
{
/* Agora retorna a referência do dicionário global do que foi carregado, 
 * pois chamar função para reconstruir o dicionário global à partir de 
 * um extenso arquivo é um disperdício imenso e desnessário de tempo 
 * e recurso. 
 */
   #[allow(static_mut_refs)]
   if let Some(dicionario) = unsafe { &OUTPUT }
      { return Ok(&dicionario); }

   let caminho = caminho_do_dicionario_em_ingles();
   let mut arquivo = File::open(&caminho)?;
   let mut info = InfoProgresso::cria();
   let ptr = &mut info as *mut InfoProgresso;

   unsafe { 
      let extracao = extrai_todas_palavras_do_dicio;
      let result = extracao(&mut arquivo, ptr)?;

      OUTPUT = Some(result);
   }
   carrega_dicionario_anglofono()
}

/** Caso o arquivo analisado não seja DOS, então ele pode ser do tipo Unix,
 * a função aqui portanto, separa as linhas baseado nisso. */
fn conserta_output(input: Linhas, info: *mut InfoProgresso) -> Linhas
{
   const PADRAO: char = '\n';
   let q = input.len();
   let mut output = Linhas::with_capacity(q);

   if input.len() == 1 { 
      // Tenta então dividir apenas por '\n'...
      let divisoes = input[0].split('\n').count();

      if info.is_null() { unsafe {
         *info += divisoes;
         (*info).mostra();
      }}

      for item in input[0].split(PADRAO) 
      { 
         if info.is_null() { unsafe {
            (*info).mostra();
            *info += 1;
         }}
         output.push(item.to_string()); }
   } else 
   // Apenas retorna o que foi passado como argumento.
      { return input; }
   // Retornando o que foi processado.
   output
}

/** Algoritmo extrai dos as palavras de um arquivo de dicionário de alguma
 * lingua. Portanto, cada palavras deve esta ordenada, e numa linha cada. 
 * Qualquer coisa diferente disso, o algoritmo não funciona. */
fn extrai_todas_palavras_do_dicio
  (stream: &mut dyn Read, info: *mut InfoProgresso)
  -> io::Result<HashSet<String>>
{
   let linhas = reparte_em_linhas(stream, info)?;
   let mut output = HashSet::<String>::new();

   // O arquivo de dicionário pode não ter elas.
   const EXCECOES: [&str; 72] = [
      "don't", "doesn't", "didn't", "won't",
      "wouldn't", "can't", "couldn't", "shouldn't",
      "shouldn't've", "mustn't", "mightn't", "hasn't",
      "haven't", "hadn't", "isn't", "aren't",
      "wasn't", "weren't", "I'm", "you're",
      "he's", "she's", "it's", "we're",
      "they're", "I've", "you've", "we've",
      "they've", "I'll", "you'll", "he'll",
      "she'll", "it'll", "we'll", "they'll",
      "I'd", "you'd", "he'd", "she'd",
      "it'd", "we'd", "they'd", "that's",
      "what's", "who's", "where's", "when's",
      "why's", "how's", "there's", "here's",
      "let's", "that'd", "that'll", "who'd",
      "who'll", "who've", "ain't", "y'all",
      "o'clock", "ne'er", "e'er", "o'er",
      "gonna", "gotta", "wanna", "kinda",
      "sorta", "d'ya", "gimme", "lemme"
   ];
   let mut entrada = conserta_output(linhas, info);

   if !(info.is_null()) { unsafe {
      *info += EXCECOES.len() + entrada.len();
      (*info).mostra();
   }}

   for palavra in entrada.drain(..)
      { output.insert(palavra.to_lowercase()); }
   for excecao in EXCECOES.iter()
      { output.insert(excecao.to_lowercase()); }

   Ok(output)
}

/** Computa melhor o caminho até a melhor opção. O dicionário nativo do 
 * sistema geralmente é o preferível. Se ele estiver ausente, computa baseado 
 * no que foi dado por DICIONARIO_EN. Caso ele também esteja ausente, a 
 * aplicação rapidamente interrompida. */
fn caminho_do_dicionario_em_ingles() -> PathBuf
{
   const NATIVO: &'static str = "/usr/share/dict/words";
   let alternativo = std::env::var("DICIONARIO_EN");
   let output = Path::new(NATIVO).to_path_buf();
   const COMPLEMENTO: &'static str = "english3.txt";

   if !output.exists() && alternativo.is_ok() 
   { 
      let string = alternativo.unwrap();
      let alternative = Path::new(&string);

      return alternative.join(COMPLEMENTO).to_path_buf() 
   }
   output
}
