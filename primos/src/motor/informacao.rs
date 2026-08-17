
use std::time::{Instant, Duration};
use std::mem::{size_of, transmute, zeroed};
use std::fmt::{Debug, Formatter, Result as ResultFmt};
use std::cell::{RefCell};
use crate::motor::constantes::{BUFFER_INFO, CICLO_DE_MEDIA, Primos};

// Tamanho do buffer das arrays abaixo.


/* Estruturas para capturar metadados importantes durante o processamento
 * de Primos.*/
pub struct InfoDeProcessamento {
   // Registrando tempo geral de processamento.
   pub relogio: Instant,

   // Total de primos encontrados.
   pub total_primos: [usize; BUFFER_INFO],

   // Marca de tempo marcada a cada registro de informação.
   pub tempo: [Duration; BUFFER_INFO],

   // Percentual referente a cada thread.
   pub percentual: [f64; 4],
   
   // Guarda a atual posição de cada registro novo realizado.
   pub cursor: usize,
}

fn delta_quantia(obj: &InfoDeProcessamento) -> usize
{
   let p = obj.cursor;
   let (qtd_a, qtd_b): (isize, isize);

   if obj.cursor >= 1 {
      qtd_a = obj.total_primos[p - 1] as isize;
      qtd_b = obj.total_primos[p] as isize;
   } else { 
      qtd_a = 0;
      qtd_b = obj.total_primos[p] as isize;
   }
      
   (qtd_b - qtd_a).abs() as usize
}

fn delta_tempo(obj: &InfoDeProcessamento) -> Duration
{
   let p = obj.cursor;
   let (a, b): (Duration, Duration);

   if obj.cursor >= 2 {
      a = obj.tempo[p - 1];
      b = obj.tempo[p - 2];
   } else { 
      b = Duration::new(0, 0);
      a = obj.tempo[p];
   }
   // Variação de tempo calculada adequadamente.
   a.checked_sub(b).unwrap_or(a)
}

fn media_de_variacao_de_primos_processado(obj: &InfoDeProcessamento) 
  -> usize
{
   // Apelido para facilitar escrita:
   let N = CICLO_DE_MEDIA;
   let A = &obj.total_primos;

   if obj.cursor >= N && obj.cursor < (BUFFER_INFO - N)
   {
      let i = obj.cursor - N;
      let f = obj.cursor - 1;
      let S: usize = {
         (i..=f).map(|p| (A[p + 1] as isize,A[p] as isize))
            .map(|(a, b)| (a - b).abs() as usize).sum()
      };
      return S / N;

   } else  
      { return obj.total_primos[0] }
}

fn media_de_tempo_de_lote_processado(obj: &InfoDeProcessamento) -> Duration
{
   // Apelido para facilitar escrita:
   let N = CICLO_DE_MEDIA;
   let arr_t = &obj.tempo;
   let arr_q = &obj.total_primos;
   let p = obj.cursor;

   if (obj.cursor > 0) && (obj.cursor < BUFFER_INFO)
   {
      // Variação de primos de um marco para o outro.
      let quantia = delta_quantia(obj);
      // Tempo decorrido até o acréscimo da variação acima.
      let delta = delta_tempo(obj);

      /* Como a quantia acrescentada de um marco para outro nem sempre 
       * é exatamente cem, assumimos então que, todos estes lotes de 
       * de acrescimos durante o período, conseguiram ter o lote no mesmo
       * tempo, ou próximo, então dividimos o tempo obtido por este fator. 
       */
      delta / (quantia as u32 / 100)
   } else
   /* Se o cursor estiver no começo, apenas retorna o atual tempo registrado
    * nele. Se for o começo do processamento não fará diferença, caso seja
    * devido a "renicialização da array", só ficará constante por um breve
    * período de tempo. */
      { arr_t[0] }
}

fn media_de_percentuais(array: &[f64]) -> f64
   { array.iter().map(|x| *x as f64).sum::<f64>() / array.len() as f64 }

fn primos_encontrados_por_seg(obj: &InfoDeProcessamento) -> f64
{
   let mut ts = Duration::new(0, 0); 
   let mut qp = 0;
   let limite = Duration::from_secs(1);
   let mut p = obj.cursor;
   let mut t: Duration;
   let mut count: f64 = 0.0;

   loop {
      if p == 0 
         { return delta_quantia(obj) as f64; } 
      else 
         { p -= 1; }
      if ts > limite { break; }

      let a = obj.tempo[p + 1];
      let b = obj.tempo[p];

      t = a.checked_sub(b).unwrap_or(Duration::new(0, 0));
      ts = ts.checked_add(t).unwrap();
      qp += delta_quantia(obj);
      count += 1.0;
   }
   (qp as f64) / count
}

impl InfoDeProcessamento 
{
   /* Tempo do ciclo que um registro novo deste tipo de dado deve ser
    * realizado. Um décimo de segundo. */
   pub const LIMITE: Duration = Duration::from_millis(100);

   pub fn nova() -> Self {
      InfoDeProcessamento { 
         relogio: Instant::now(), 
         cursor: 0,
         percentual: [0.0; 4],
         total_primos: [usize::MIN; BUFFER_INFO], 
         tempo: [Duration::new(0, 0); BUFFER_INFO], 
      }
   }

   fn extrai_bytes<T: Sized>(data: &T) -> Vec<u8>
   {
   /* Pega os bytes do tipo da referência passada, e coloca numa array 
    * dinâmica. Na ordem que são lidos, ou seja, esquerda-direita. */
      let size = size_of::<T>();
      let mut array = Vec::<u8>::with_capacity(size);
      let ptr_of_t = unsafe { transmute::<&T, *const T>(data) };
      let ptr = ptr_of_t as *const u8;

      println!("Colocando os {} bytes na fila ...", size);
      for k in 1..=size 
         { array.push(unsafe { *ptr.add(k - 1) }); }
      array
   }

   // A serialização em bytes, seguirá a ordem que foi codificada.
   pub fn serializa(&self) -> Vec<u8> 
      { Self::extrai_bytes(self) }
   
   pub fn deserializa(bytes: &[u8]) -> Self {
      let sz = size_of::<Self>();
      let mut objeto: Self = unsafe {zeroed()};
      let ptr_obj: *mut Self;

      unsafe { 
         ptr_obj = transmute::<&mut Self, *mut Self>(&mut objeto);
         objeto = std::ptr::read(ptr_obj as *const Self);
      }

      // Tem que ser do meio tamanho que o tipo dado!
      assert_eq!(bytes.len(), sz);
      // Dereferenciando já no tipo que o ponteiro se transforma.
      objeto
   }
}

impl PartialEq for InfoDeProcessamento {
   fn eq(&self, other: &Self) -> bool 
   {
      (self.percentual[0] - other.percentual[0]).abs() < 0.05 &&
      (self.total_primos == other.total_primos) &&
      (self.tempo == other.tempo)
   }
}

impl Debug for InfoDeProcessamento {
   fn fmt(&self, fmt: &mut Formatter) -> ResultFmt 
   {
      let acrescidos = media_de_variacao_de_primos_processado(self);
      let tempo_do_lote = media_de_tempo_de_lote_processado(self);
      let taxa_de_encontro = primos_encontrados_por_seg(self);
      let tp = if self.cursor > 0 { self.total_primos[self.cursor - 1]} else { 0 };
      let percentual = media_de_percentuais(&self.percentual[..]);

      let string_campos = [
         format!("{} primos acrescidos", acrescidos),
         format!("{:>6.1}% da varredura", percentual),
         format!("{:8.1?} um lote de 100", tempo_do_lote),
         format!("{:8.1?} primos/seg", taxa_de_encontro),
         format!("{:10.1?} primos no total", tp),
      ];
      let iteracao = string_campos.iter();

      fmt.debug_list().entries(iteracao).finish()      
   }
}


#[allow(non_snake_case, unused_imports)]
#[cfg(test)]
mod tests {
   use super::
      {Instant, Duration, size_of, InfoDeProcessamento, transmute};

   #[test]
   fn tamanho_em_bytes_de_algumas_estruturas() {
      unimplemented!();
   }

   #[test]
   fn serializacao_de_InfoDeProcessamento() {
      unimplemented!();
   }
}
