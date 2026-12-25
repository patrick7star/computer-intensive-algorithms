#include "modelos.h"
// Biblioteca padrão do C:
#include <stdlib.h>


static void desenha_delimitacao(WINDOW* j, Ponto a, Ponto b)
{
   const int PALETA = COLOR_PAIRS - 1;
   const char CHAR = '+';
   int Lh = b.x - a.x, Lv = b.y - a.y;

   init_pair(PALETA, COLOR_WHITE, -1);
   attron(COLOR_PAIR(PALETA) | A_NORMAL);
   mvwhline(j, a.y - 1, a.x - 1, CHAR, Lh + 2);
   mvwhline(j, b.y + 1, a.x - 1, CHAR, Lh + 2);
   mvwvline(j, a.y - 1, a.x - 1, CHAR, Lv + 3);
   mvwvline(j, a.y - 1, b.x + 1, CHAR, Lv + 3);
   attroff(COLOR_PAIR(PALETA) | A_NORMAL);
}

Mural mural_new(WINDOW* In)
{
// O novo Mural segue a janela instanciada do ncurses, no caso sua dimensão.
   Mural self;
   int Lh, Lv;
   Ponto a, b;
   const int MARGEM = 5;

   Lh = getmaxx(In) - 2 * MARGEM;
   Lv = getmaxy(In) - 2 * MARGEM;
   a = cria_ponto(MARGEM, MARGEM);
   b = cria_ponto(Lv + a.y, Lh+ a.x);
   self.lista = cria_al();
   self.limites[0] = a;
   self.limites[1] = b;
   self.tela = In;

   // Mostrando a delimitação das lacunas. Os complementos ao comprimento são
   // para ajustar a linha de divisão, já que o cálculo não foi bem feito.
   desenha_delimitacao(self.tela, a, b);
   return self;
}

void mural_render(Mural self)
{
/* Constrói toda parte do mural. Ele desenha as 'Peças', então rendereiza
 * objetos desenhados e as cores. */
   Vec list = self.lista;
   int n, T = length_al(list); 
   GenT obj = NULL;
   WINDOW* tela = self.tela;
   Peca* ptr = NULL;

   for (n = 0; n < T; n++) 
   {
      obj = get_al(list, n);
      ptr = (Peca*)obj;
      peca_draw(*ptr, tela);
   }
   refresh();
}

bool mural_contains(Mural self, Peca In)
{
// Verifica se a 'Peça' já foi adicionada no 'Mural'.
   Vetor list = self.lista;
   int m, amount = length_al(list);
   Ponto a, b;
   GenT X = NULL;
   Peca* x = NULL;
   
   for (m = 0; m < amount; m++)
   {
      X = get_al(list, m);
      x = (Peca*)X;
      a = (*x).coordenada;
      b = In.coordenada;

      if (eq_ponto(a, b))
         return true;
   }
   return false;
}

bool mural_add(Mural self, Peca In)
{
/* Tenta adicionar a 'Peça' dada. Se a posição já está preenchida, a inserção
 * é imediatamente recusada. */
   int size = sizeof(Peca);
   Peca* obj = malloc(size);
   Vetor lista = self.lista;
   
   if (!mural_contains(self, In))
      { push_al(lista, peca_box(In)); return true; }
   return false;
}

void mural_drop(Mural self) 
{ 
/* Libera o mural. Como há uma lista dinâmica nele, está que por sim já tráz
 * partes alocadas dinamicamente nela. O objeto que ela retém também é alocada
 * dinâmicamente. Tudo é liberado! */
   GenT obj = NULL;
   int count = 0;

   while (!empty_al(self.lista))
   {
      obj = pop_al(self.lista);
      free(obj);
      count++;
   }
   #ifdef NDEBUG
   printf("Todos %d liberados.\n", count);
   #endif
   destroi_al(self.lista); 
}


#ifdef __unit_tests__
#include "computa.h"
#include "tela.h"
#include <string.h>
#include "teste.h"

TESTE mostrando_palavras_na_tela(void);
TESTE todas_cores_alternadamente(void);

int main(int qtd, char* args[], char* env[]) 
{
   executa_testes_b(
      true, 2,
         Unit(mostrando_palavras_na_tela, false),
         Unit(todas_cores_alternadamente, true)
         );
   return EXIT_SUCCESS;
}

TESTE todas_cores_alternadamente(void)
{
   Tela obj = tela_new();
   Mural wall = mural_new(tela_ref(obj));
   Ponto posicao, inicio, final; 
   int cor = 92;
   Peca atual;
   const int QTD = 45;
   
   inicio = wall.limites[0];
   posicao = inicio;
   final = wall.limites[1];
   tela_set_framerate(obj, 50);

   do {
      atual = peca_new(cor, posicao);
      peca_draw(atual, tela_ref(obj));

      if (cor < 92) {
         cor = 92; continue;
      } else
         cor = (cor + 1) % 130;

      if (posicao.x < final.x)
         posicao.x++;
      else {
         posicao.y += 1;
         posicao.x = inicio.x;
      }
      tela_render(obj);
   } while(!point_eq(posicao, final));
   tela_drop(obj);

   point_debug(posicao);
   point_debug(final);
   printf("Número de Cores: %d\n", COLORS);
}

TESTE mostrando_palavras_na_tela(void)
{
   Tela instancia = tela_new();
   char buffer[0xff];
   Ponto dimensao; 
   int n, x, y, X, Y, t;
   const int QTD = 45;
   
   for (n = 1; n < QTD; n++)
   {
      dimensao = tela_dimensao(instancia);
      y = dimensao.y;
      x = dimensao.x;
      sprintf(buffer, "%3d x %3d", x, y);
      t = strlen(buffer);
      Y = y / 2;
      X = (x - t) / 2;

      wclear(tela_ref(instancia));
      mvaddstr(Y, X, buffer);
      tela_render(instancia);
   }
   tela_drop(instancia);
}

#endif
