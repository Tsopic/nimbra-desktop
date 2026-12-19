# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Acerca do Nimbra
menu-app-check-for-updates = Procurar atualizações…
menu-app-settings = Definições…
menu-app-hide-nimbra = Ocultar Nimbra
menu-app-hide-others = Ocultar outras
menu-app-show-all = Mostrar tudo
menu-app-quit-nimbra = Sair do Nimbra

menu-file = Ficheiro
menu-file-new-message = Nova mensagem
menu-file-check-for-mail = Verificar correio
menu-file-print-conversation = Imprimir conversa…
menu-file-print-this-message = Imprimir esta mensagem…
menu-file-close-window = Fechar janela

menu-edit = Edição
menu-edit-cut = Cortar
menu-edit-copy = Copiar
menu-edit-paste = Colar
menu-edit-select-all = Selecionar tudo
menu-edit-find-mail = Procurar correio
menu-edit-command-palette = Paleta de comandos…

menu-view = Visualização
menu-view-show-or-hide-sidebar = Mostrar ou ocultar barra lateral
menu-view-show-or-hide-list = Mostrar ou ocultar lista
menu-view-original-formatting-or-reader = Formatação original ou leitor
menu-view-default-text-size = Tamanho de texto predefinido
menu-view-bigger-text = Texto maior
menu-view-smaller-text = Texto menor
menu-view-actual-size = Tamanho real
menu-view-zoom-in = Ampliar
menu-view-zoom-out = Reduzir

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Aspeto
menu-appearance-system = Sistema
menu-appearance-light = Claro
menu-appearance-dark = Escuro
menu-appearance-switch-light-and-dark = Alternar entre claro e escuro

menu-message = Mensagem
menu-message-reply = Responder
menu-message-reply-all = Responder a todos
menu-message-forward = Reencaminhar
menu-message-forward-as-attachment = Reencaminhar como anexo
menu-message-mark-done = Marcar como concluído
menu-message-mark-read-or-unread = Marcar como lida ou não lida
menu-message-star = Marcar com estrela
menu-message-snooze = Adiar…
menu-message-move-to = Mover para…
menu-message-move-to-trash = Mover para o lixo
menu-message-report-spam = Denunciar spam
menu-message-undo = Desfazer

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Janela
menu-window-minimize = Minimizar
menu-window-close-window = Fechar janela

menu-window-button-minimize = Minimizar
menu-window-button-maximize = Maximizar
menu-window-button-restore = Restaurar

menu-help = Ajuda
menu-help-report-a-problem = Comunicar um problema…
menu-help-keyboard-shortcuts = Atalhos de teclado
menu-help-release-notes = Notas de versão
menu-help-diagnostics = Diagnóstico…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Nova mensagem
menu-dock-inbox = Caixa de entrada
menu-dock-starred = Com estrela
menu-dock-snoozed = Adiados
menu-dock-drafts = Rascunhos
menu-dock-sent = Enviados

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Escreva um comando, uma caixa de correio ou palavras a pesquisar
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Pasta ou etiqueta
        [one] Pasta ou etiqueta
       *[other] Pasta ou etiqueta para { $n } conversas
    }
palette-move-to = Mover para…
palette-label = Etiquetar…
palette-hide-images = Ocultar imagens na vista de leitura
palette-show-images = Mostrar imagens na vista de leitura
palette-snooze = Adiar…
palette-all-inboxes = Todas as caixas de entrada
# Beside an account's row, dimmed.
palette-account = Conta
# The last row while typing; $words is what was typed.
palette-search-mail = Pesquisar “{ $words }” no correio
palette-inbox = Caixa de entrada
palette-spam = Spam
palette-new-folder = Nova pasta…
palette-new-label = Nova etiqueta…
# Group headings, shown in capitals.
palette-head-conversation = Esta conversa
palette-head-commands = Comandos
palette-head-go-to = Ir para
palette-head-mail = Correio
palette-head-recent = Recentes
palette-head-move-to = Mover para
palette-head-everywhere = Em todo o lado
# The badge before the field in Move to.
palette-move-to-badge = Mover para
palette-nowhere = Ainda não há para onde mover isto.
palette-no-matches = Sem correspondências
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Mover
palette-enter-open = Abrir
palette-enter-search = Pesquisar
palette-enter-run = Executar
palette-hint-navigate = Navegar
palette-hint-commands = Comandos
palette-hint-close = Fechar

menu-message-view-source = Ver código-fonte (.eml)
palette-view-source = Ver mensagem em bruto (.eml)
palette-copy-source = Copiar mensagem em bruto (.eml)
