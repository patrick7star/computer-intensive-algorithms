#include "computa.h"
#include "aleatorio.h"
// Bibliotecas do Linux(API glibc):
#include <time.h>

static uint16_t sorteia_uma_cor(void);
#ifdef NDEBUG
static void tirador_de_potencia(void);
#endif

Ponto ponto_aleatorio(Ponto a, Ponto b)
{
/* Retorna o Ponto delimitado pelos pontos 'a' e 'b', com as perpendiculares
 * de cada ponto incluso. No caso aqui, o ponto 'a' é o superior esquerdo,
 * e o 'b' o inferior direito.
 */
   uint16_t x, y;

   x = inteiro_positivo(a.y, b.x);
   y = inteiro_positivo(a.y, b.y);
   return cria_ponto(y, x);
}

Peca sorteia_uma_nova(Mural obj)
{
// Sorteia uma 'Peca' aleatório válido baseado no 'Mural' dado.
   Ponto a,b, result;

   a = obj.limites[0];
   b = obj.limites[1];
   result = ponto_aleatorio(a, b);

   return peca_new(sorteia_uma_cor(), result);
}

void* preenche_todas_lacunas(void* args)
{
   Mural obj, *ptr = NULL; 

   ptr = (Mural*)args;
   obj = *ptr;

   do {
      mural_add(obj, sorteia_uma_nova(obj)); 
      #ifdef NDEBUG
      tirador_de_potencia();
      #endif
   } while (!totalmente_preenchido(obj));

   return NULL;
}

bool totalmente_preenchido(Mural self)
{
/* Verifica se todas lacunas foram preenchidas. 
 *   Já se tratando do algoritmo, ele consiste em mapear todas posições do 
 * da área permitida, então verificar item por item do que foi adicionado
 * com estas coordenadas. */
   Ponto a, b, c, d;
   Vector list = self.lista;
   int m, n, p, TOTAL = length_al(list);
   GenT item = NULL;
   Peca* ptr = NULL;

   a = self.limites[0];
   b = self.limites[1];

   /* Mapea todas coordenadas da área válida, então verifica na lista de
    * lacunas preenchidas se tal coordenada já foi. Se não achar uma que não 
    * foi, a checagem pode ser considerada completa, ou seja, o mural não 
    * está preenchido. */
   for (m = a.x; m <= b.x; m++)
   {
      for (n = a.y; n <= b.y; n++)
      {
         c = cria_ponto(n, m); 

         for (p = 0; p < TOTAL; p++)
         {
            item = get_al(list, p);
            ptr = (Peca*)item;
            d = (*ptr).coordenada; 

            if (eq_ponto(c, d))
               return false;
         }
      }
   }
   // Se não houver nenhum retorno nos loops acima, então o mural pode ser
   // considerado completamente preenchido.
   return true;
}


static uint16_t sorteia_uma_cor(void)
   { return inteiro_positivo(92, 99); }

#ifdef NDEBUG
static void tirador_de_potencia(void)
{
   const struct timespec PAUSA = {0, 12e2};
   nanosleep(&PAUSA, NULL);
}
#endif

