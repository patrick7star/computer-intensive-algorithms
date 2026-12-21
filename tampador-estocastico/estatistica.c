
const int MAXIMO_ARRAY = 500;

typedef struct {
   size_t recusados[MAXIMO_ARRAY];
   size_t aceitos[MAXIMO_ARRAY];

   // Preenchimentos por microsegundo.
   double taxa_us[MAXIMO_ARRAY];
} Estatistica;
