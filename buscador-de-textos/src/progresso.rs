// Biblioteca padrão do Rust:
use std::time::{Duration, Instant};
use std::ops::{AddAssign};

#[allow(unused)]
pub type IP<'a> = InfoProgresso<'a>;

pub struct InfoProgresso<'x> {
   pub status: &'x str,
   pub atual: usize,
   pub total: usize,

   cronometro: Instant,
}

impl InfoProgresso<'_>
{
   pub fn cria() -> Self 
   {
      Self { status: "", atual: 0, total: 0, cronometro: Instant::now() }
   }

   pub fn mostra(&mut self) 
   {
      let limite = Duration::from_millis(500);

      if self.cronometro.elapsed() > limite
      {
         println!(
            "{:.>30} {:3.0}% ({}/ {})", 
            self.status, self.percentual(), self.atual, self.total
         );
         self.cronometro = Instant::now();
      }
   }

   fn percentual(&self) -> f32
      { (self.atual as f64 / self.total as f64) as f32 }
}

impl AddAssign<usize> for InfoProgresso<'_>
{
   fn add_assign(&mut self, outro: usize)
   {
      // Se for apenas, um, então é o incremento.
      if outro == 1
         { self.atual += 1; }
      // Mas que um, ele aumenta o total.
      else if outro > 1
         { self.total += outro; }
      // Fora destes dois, então ele interrompe o programa, provalvemente
      // é um erro.
      else { panic!("Não permitido zero!"); }
   }
}
