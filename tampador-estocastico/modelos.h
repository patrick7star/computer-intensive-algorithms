#ifndef _MODELOS_H_
#define _MODELOS_H_
// Biblioteca externas:
#include <ncurses.h>
#include "ponto.h"
#include "listaarray_ref.h"

 typedef struct { Vetor lista; Ponto limites[2]; WINDOW* tela; } Mural;
 typedef struct { int cor; Ponto coordenada; } Peca;

 Mural mural_new      (WINDOW*);
 void  mural_render   (Mural self);
 bool  mural_contains (Mural self, Peca);
 bool  mural_add      (Mural self, Peca);
 void  mural_drop     (Mural self);

 Peca    peca_new    (int, Ponto);
 void    peca_draw   (Peca self, WINDOW*);
 Peca*   peca_box    (Peca self);
 void    peca_drop   (Peca* self);

#endif
