# Vesuvio

Gerenciador local da área de transferência para macOS. O núcleo em Rust guarda, limita, deduplica e serializa o histórico. Uma interface nativa em Swift/AppKit integra barra de menus, busca, teclado e a área de transferência. Não utiliza bibliotecas de terceiros nem renderiza HTML.

## Usar

- Abra **Vesuvio.app**. Depois copie um texto ou uma imagem; não captura retroativamente o item que já estava na área de transferência quando o app abriu.
- Abra o histórico pelo ícone de prancheta ou por **Control + Option + Command + V**. O painel compacto fecha ao perder foco ou com Esc. Filtre pelo texto ou formato da imagem, use ↑/↓ para navegar e Enter, clique ou ⌘1–9 para copiar. Use ⋯ (ou clique direito no ícone) para as opções. A colagem continua sendo feita no app de destino.
- Imagens PNG, JPEG, TIFF e HEIC diretamente copiadas são restauradas no formato original; a prévia exibe o primeiro quadro com tamanho reduzido. Um link, arquivo selecionado no Finder ou HTML com uma referência a imagem não é tratado como imagem.
- O histórico fica em memória por padrão, com até 100 itens e 48 MiB. Itens ocultos/transitórios identificados pelos apps de origem são ignorados, mas isso não detecta todo texto sensível. Você pode pausar a captura no menu.
- Para persistir entre sessões, ative **Guardar histórico no Mac**. O arquivo tem acesso restrito ao usuário, mas não é criptografado pelo Vesuvio. Desligar a opção para novas gravações não apaga o arquivo existente.
- Não altera o Maccy, não importa o histórico dele e não inicia com o Mac automaticamente.

## Compilar e testar

Execute `./build.sh` em um Mac com Rust e as ferramentas de linha de comando da Apple. O script produz um app assinado localmente, sem distribuição ou notarização. Rode `Vesuvio.app/Contents/MacOS/Vesuvio --self-test` em uma sessão gráfica para testar painel, busca, prévia e ida e volta no pasteboard de teste privado. `--demo` usa conteúdo fictício e não acessa a área de transferência geral.
