# KM3X-RDNA1-Compatibility

[English](README.md)

![KM-3X](https://img.shields.io/badge/KM--3X-v1.4.0--alpha-39FF14?labelColor=111111)

Pesquisa experimental de compatibilidade gráfica e otimização de runtime para AMD RDNA1. Esta alpha de código-fonte extrai algoritmos de planejamento na CPU do runtime KM-3X V1.4 para uma biblioteca Rust independente.

| Componente | Função |
| --- | --- |
| Índice de intervalos | Mantém os extremos de bytes por alocação conforme mudam os slots de descritores bindless. |
| Planejador de comparações | Agrupa pedidos adjacentes ou sobrepostos e reaproveita as saídas dentro da mesma alocação. |
| Política de admissão | Calcula um limite de submissões em voo a partir do sinal de pressão recebido. |

O runtime privado investigou GPUs sem mesh shaders nativos, custo de pipelines D3D12 e pressão de memória compartilhada em um Ryzen 7 5700X com RX 5700 XT (RDNA1, 8 GB), 16 GB de RAM e Windows/D3D12. A expansão compute de mesh shaders e o suporte inicial à RDNA1 vieram do upstream. O pacote público contém algoritmos de CPU e testes sintéticos. A integração D3D12, o tradutor de shaders, o decodificador de texturas e a execução de títulos ficam fora desta alpha.

## Compilação e testes

Use Rust 1.88 ou mais recente. No alvo MSVC para Windows, instale as ferramentas C++ do Visual Studio e um SDK do Windows. Na raiz do checkout, execute:

```powershell
cargo build --release --locked --offline
cargo test --locked --offline
cargo fmt --check
cargo clippy --all-targets --locked --offline -- -D warnings
```

Consulte o [microbenchmark sintético de CPU](benchmarks/README.md) e os [resultados da validação](docs/VALIDATION.md). Os números do runtime privado são históricos. FPS, equivalência visual e comportamento da fila em gameplay continuam sem validação nesta alpha.

## Histórico e créditos

A V1.2 adicionou o planejamento de comparações e instrumentação de GPU. A V1.3 investigou varredura de descritores, memória e draws indiretos. A V1.4 adicionou índice incremental, admissão adaptativa e supressão de bindings repetidos no runtime privado. A extração pública e a documentação usaram ferramentas assistidas por IA, com conferência na fonte local e em testes sintéticos.

O KM-3X é derivado de Marvisak/VIctory, DanShag/deVIant, ITzNomadic/VIctory e coindevv/Victory_RDNA1. Consulte [atribuição](NOTICE.md), [licenças de terceiros](THIRD_PARTY_LICENSES.md) e a [licença GPL](LICENSE). Projeto experimental independente, sem afiliação à Rockstar Games.
