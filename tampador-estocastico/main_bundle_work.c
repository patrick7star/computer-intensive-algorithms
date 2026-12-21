/*   O objetivo do programa é preencher todos os buracos presentes na tela
 * por tentativa e erro. Todo tentativa se dará por meio de um sorteio de 
 * par ordenado aleatório. Ele não verificará se tal lacuna já foi preenchida,
 * apenas se todas as lacunas foram. Óbvio que haverá informações e dados
 * para das lacunas preenchidas, mas o lançamento de uma nova não será 
 * computada com base nesta informação. Isso é claro, só é necessário para
 * o o progresso do algoritmo. Também, o números de lacunas a serem totalmente
 * preenchidas dependente exclusivamente da dimensão do terminal utilizado,
 * se ele é maior ou menor, fica em quanto o usuário que lançou o programa o
 * fez.
 *   A interface do programa, inicialmente, será feita por meio do ncurses.
 * Cada lacuna será um caractére, colorido ou não. Futuramente, também será
 * transportado para modo de texto, ou seja, sem visualização, apenas o 
 * progresso. E também, interface gŕafica, apesar de este último complicar
 * bem o código, já que será baseado na área que um poligôno retângulo que 
 * tem uma abrangente intervalo de pixels.
 */

// Biblioteca padrão do C:
#include <stdlib.h>
#include <stdio.h>
#include <time.h>
#include <string.h>
// Bibliotecas externas:
#include "ponto.h"
#include "listaarray_ref.h"
#include "dados-testes.h"
#include "aleatorio.h"
// Bibliotecas do Linux(API glibc):
#include <ncurses.h>
#include <pthread.h>

// Definições de alguns objetos necessários no programa.
typedef struct { int cor; Ponto coordenada; } Peca;
typedef struct { Vetor lista; Ponto limites[2]; WINDOW* tela; } Mural;

Peca peca_new(int, Ponto);

static Ponto ponto_aleatorio(Ponto a, Ponto b)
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

static uint16_t sorteia_uma_cor(void)
   { return inteiro_positivo(92, 99); }

static Peca sorteia_uma_nova(Mural obj)
{
// Sorteia uma 'Peca' aleatório válido baseado no 'Mural' dado.
   Ponto a,b, result;

   a = obj.limites[0];
   b = obj.limites[1];
   result = ponto_aleatorio(a, b);

   return peca_new(0, result);
}

Peca peca_new(int cor, Ponto posicao)
   { return (Peca){sorteia_uma_cor(), posicao}; }

void peca_draw(Peca self, WINDOW* j)
{
   int x = self.coordenada.x, 
       y = self.coordenada.y;
   int cor = self.cor;
   const char SIMBOLO = '.';

   mvaddch(y, x, SIMBOLO | COLOR_PAIR(cor));
}

Mural mural_new(WINDOW* In)
{
// O novo Mural segue a janela instanciada do ncurses, no caso sua dimensão.
   Mural self;
   uint16_t X, Y;
   Ponto a, b;

   X = getmaxx(In) - 4;
   Y = getmaxy(In) - 4;
   a = cria_ponto(3, 3);
   b = cria_ponto(Y, X);
   self.lista = cria_al();
   self.limites[0] = a;
   self.limites[1] = b;
   self.tela = In;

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
   Peca* y = NULL;
   
   for (m = 0; m < amount; m++)
   {
      X = get_al(list, m);
      y = (Peca*)X;
      a = (*y).coordenada;
      b = In.coordenada;

      if (eq_ponto(a, b))
         return true;
   }
   return false;
}

void mural_add(Mural self, Peca In)
{
/* Tenta adicionar a 'Peça' dada. Se a posição já está preenchida, a inserção
 * é imediatamente recusada. */
   int size = sizeof(Peca);
   Peca* obj = malloc(size);
   Vetor lista = self.lista;
   
   // /*
   if (!mural_contains(self, In))
   {
      *obj = In;
      push_al(lista, obj);
   }
   // */
   /*
      *obj = In;
      push_al(lista, obj);
   */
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

bool mural_full(Mural self)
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

#ifdef NDEBUG
void desacelera_ciclo(void)
{
   const struct timespec PAUSA = {0, 12e4};
   nanosleep(&PAUSA, NULL);
}
#endif

void* preenche_todas_lacunas(void* args)
{
   Mural obj, *ptr = NULL; 

   ptr = (Mural*)args;
   obj = *ptr;

   do {
      mural_add(obj, sorteia_uma_nova(obj)); 
      #ifdef NDEBUG
      desacelera_ciclo();
      #endif
   } while (!mural_full(obj));

   return NULL;
}

void inicia_paleta_de_cores(void)
{
   // Inicialização das paletas de cores.
   init_pair(99, COLOR_WHITE, COLOR_WHITE);
   init_pair(98, COLOR_MAGENTA, COLOR_MAGENTA);
   init_pair(97, COLOR_YELLOW, COLOR_YELLOW);
   init_pair(96, COLOR_BLUE, COLOR_BLUE);
   init_pair(95, COLOR_CYAN, COLOR_CYAN);
   init_pair(94, COLOR_RED, COLOR_RED);
   init_pair(93, COLOR_GREEN, COLOR_GREEN);
   init_pair(92, COLOR_BLACK, COLOR_BLACK);
}

int main(int qtd, char* args[], char* env[]) 
{
   WINDOW* janela = initscr();
   Mural area = mural_new(janela);
   pthread_t filler;

   pthread_create(&filler, NULL, preenche_todas_lacunas, &area);
   // Configuração da janela.
   start_color();
   use_default_colors();
   noecho();
   nocbreak();
   curs_set(0);
   box(janela, 0, 0);
   inicia_paleta_de_cores();

   for (auto i = 0; i < 5; i++)
   {
      mural_render(area);
      napms(700);
   }
   // pthread_join(filler, NULL);

   endwin();
   mural_drop(area);
   #ifdef NDEBUG
   puts("Compilou com total sucesso.");
   #endif
   return EXIT_SUCCESS;
}
