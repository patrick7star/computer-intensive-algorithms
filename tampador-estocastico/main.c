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
// Demais módulos do projeto:
#include "modelos.h"
#include "computa.h"

static void inicia_paleta_de_cores(void);
static void configuracao_da_janela(void);

int main(int qtd, char* args[], char* env[]) 
{
   WINDOW* janela = initscr();
   Mural area = mural_new(janela);
   pthread_t filler;

   configuracao_da_janela();
   inicia_paleta_de_cores();
   pthread_create(&filler, NULL, preenche_todas_lacunas, &area);

   for (auto i = 0; i < 5; i++)
   {
      mural_render(area);
      napms(700);
   }

   pthread_join(filler, NULL);
   endwin();
   mural_drop(area);

   #ifdef NDEBUG
   puts("Compilou com total sucesso.");
   #endif

   return EXIT_SUCCESS;
}

static void configuracao_da_janela(void)
{
   start_color();
   use_default_colors();
   noecho();
   nocbreak();
   curs_set(0);
}

static void inicia_paleta_de_cores(void)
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
