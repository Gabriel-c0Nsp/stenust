# Layout de estenotipia brasileira (Plover)

Referencia de teclas e ordem canonica usada pelo motor de esteno
(`domain::steno`). Consulte antes de definir flexoes, sufixos ou qualquer
template de esteno.

## Teclado

```
        #  #  #  #  #  #  #  #  #  #  #  #
    S   K  F  L     *     R  B  G  T  D
    S   T  P  R     *     W  P  H  S  Z
              A  O     E  U
```

- Barra de numero: `#` (linha de cima, toda a largura).
- Banco esquerdo: `S` (tecla alta, ocupa as duas linhas), depois as
  colunas `K/T`, `F/P`, `L/R`.
- Central: `*` (tecla alta) e as vogais `A O` (esquerda) e `E U` (direita).
- Banco direito: colunas `R/W`, `B/P`, `G/H`, `T/S`, `D/Z`.

## Ordem canonica

```
#  |  S K T F P L R  |  A O * E U  |  R W B P G H T S D Z
```

- Esquerda: `S K T F P L R`
- Meio (vogais + estrela): `A O * E U`
- Direita: `R W B P G H T S D Z`

Ao renderizar um toque, as teclas saem nessa ordem.

## Regra de fronteira

Uma unica marca separa o banco esquerdo do direito:

- `-` marca a fronteira **apenas** quando o toque nao tem vogal nem `*`.
  Ex.: `ST-S`.
- A fronteira e **omitida** quando o toque tem qualquer vogal (`A/O/E/U`)
  ou `*`, porque a propria vogal/estrela ja separa os bancos.
  Ex.: `SABG`, `-R` vira `*R` no feminino.

Espaco em branco nunca faz parte de um toque: e descartado na
canonicalizacao.

## Estrela (`*`) e feminizacao

`*` e uma tecla fisica real, nao um substituto do hifen. O feminino
adiciona `*` ao radical limpo e re-renderiza na ordem canonica:

- `-R` (reclamo) -> `*R` (reclama)
- `SABG` -> `SA*BG`
- `ST-S` -> `ST*S`

Parseie o radical limpo e insira `*`; nunca concatene a string
(`*SABG` seria mal classificado).

## Separador de toques (`/`)

`/` separa toques dentro de uma mesma entrada (N toques). Nunca ocupa a
fronteira esquerda/direita. Exemplo real: `SFRU/*EU` = usufrui (1o toque
`SFRU`, 2o toque `*EU`).

## Nao existe `M` no layout

`M` nao e uma tecla. O som de `M` no lado direito e feito com `BG`.

- Errado: `*EM`
- Certo: `*EBG` (ex.: andem = `ABPD/*EBG`)
