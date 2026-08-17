#![allow(dead_code, non_upper_case_globals)]
/*!   Por motivos de organização, todos apelidos e constantes usados neste
 * módulo estarão aqui, e definido aqui. Aqueles que não, serão de forma
 * imediata, transferidos para aqui. Mesmos estruturas de bibliotecas que 
 * são externas, logo foram importadas, porém renomeadas ficarão aqui. 
 */
extern crate utilitarios;

use std::ops::{RangeInclusive};
use std::collections::{HashSet};
use std::thread::{JoinHandle};
use std::process::{Child};
use std::io::{Error};

// Funções e estruturas externas:
use utilitarios::barra_de_progresso::ProgressoPercentual;
use utilitarios::barra_de_progresso::ProgressoTemporal;

// Abreviados para algumas estrutura de dados definidas:
pub type PP = ProgressoPercentual;
pub type PT = ProgressoTemporal;
pub type ListaDePrimos = Vec<u64>;
// Define-se com quase mil número primos a buscar.
pub const A_BUSCAR: u64 = 932;
/* Definindo um novo tipo de dados para a tupla que representa a colêtanea 
 * produzida pela varredura. */
pub type Dados = (ListaDePrimos, u64, u64, u64);
/* Apelidos de pacotes de dados que são retornados ou recebidos nas funções
 * abaixo: */
pub type Primos = HashSet<u64>;
pub type Intervalo = RangeInclusive<u64>;
pub type Intervalos = Vec<Intervalo>;
pub type Fios = Vec<JoinHandle<Primos>>;
pub type Processo = Result<Child, Error>;

// Todas constantes definidas no módulo e seus submódulos:
pub const NOME_DO_PIPE: &str = "tubulacao\0";
pub const Okay: i32 = 0;
pub const Fail: i32 = -1;
pub const In: usize = 0;
pub const Out: usize = 1;

// Buffer da array internos da estrutura de informação.
// pub const BUFFER_INFO: usize = 4 * (u8::MAX as usize);
pub const BUFFER_INFO: usize = u8::MAX as usize;
pub const CICLO_DE_MEDIA: usize = 5;

