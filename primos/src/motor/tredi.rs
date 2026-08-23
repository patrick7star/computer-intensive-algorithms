use std::{
   thread::{spawn}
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

#[allow(unused)]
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
#[allow(unused)]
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
#[allow(unused)]
pub fn divide_intervalo(i: Intervalo, qtd: usize) -> Intervalos {
   let a = *i.start();
   let b = *i.end();

   // Só reutiliza a função acima.
   intervalos_de(a, b, qtd as u64)
}


#[cfg(test)]
#[allow(non_snake_case, non_upper_case_globals)]
mod tests {
}
