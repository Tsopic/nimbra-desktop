# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = О программе Nimbra
menu-app-check-for-updates = Проверить обновления…
menu-app-settings = Настройки…
menu-app-hide-nimbra = Скрыть Nimbra
menu-app-hide-others = Скрыть остальные
menu-app-show-all = Показать все
menu-app-quit-nimbra = Завершить Nimbra

menu-file = Файл
menu-file-new-message = Новое письмо
menu-file-check-for-mail = Проверить почту
menu-file-print-conversation = Напечатать цепочку…
menu-file-print-this-message = Напечатать это письмо…
menu-file-close-window = Закрыть окно

menu-edit = Правка
menu-edit-cut = Вырезать
menu-edit-copy = Скопировать
menu-edit-paste = Вставить
menu-edit-select-all = Выбрать все
menu-edit-find-mail = Найти почту
menu-edit-command-palette = Палитра команд…

menu-view = Вид
menu-view-show-or-hide-sidebar = Показать или скрыть боковую панель
menu-view-show-or-hide-list = Показать или скрыть список
menu-view-original-formatting-or-reader = Исходное форматирование или режим чтения
menu-view-default-text-size = Обычный размер текста
menu-view-bigger-text = Крупнее текст
menu-view-smaller-text = Мельче текст
menu-view-actual-size = Реальный размер
menu-view-zoom-in = Увеличить
menu-view-zoom-out = Уменьшить

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Оформление
menu-appearance-system = Как в системе
menu-appearance-light = Светлое
menu-appearance-dark = Тёмное
menu-appearance-switch-light-and-dark = Переключить светлое и тёмное

menu-message = Письмо
menu-message-reply = Ответить
menu-message-reply-all = Ответить всем
menu-message-forward = Переслать
menu-message-forward-as-attachment = Переслать как вложение
menu-message-mark-done = Отметить готовым
menu-message-mark-read-or-unread = Отметить прочитанным или нет
menu-message-star = Пометить
menu-message-snooze = Отложить…
menu-message-move-to = Переместить в…
menu-message-move-to-trash = Переместить в корзину
menu-message-report-spam = Сообщить о спаме
menu-message-undo = Отменить

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Окно
menu-window-minimize = Свернуть
menu-window-close-window = Закрыть окно

menu-window-button-minimize = Свернуть
menu-window-button-maximize = Развернуть
menu-window-button-restore = Восстановить

menu-help = Справка
menu-help-report-a-problem = Сообщить о проблеме…
menu-help-keyboard-shortcuts = Сочетания клавиш
menu-help-release-notes = Что нового
menu-help-diagnostics = Диагностика…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Новое письмо
menu-dock-inbox = Входящие
menu-dock-starred = Помеченные
menu-dock-snoozed = Отложенные
menu-dock-drafts = Черновики
menu-dock-sent = Отправленные

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Введите команду, папку или слова для поиска
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Папка или ярлык
        [1] Папка или ярлык
        [one] Папка или ярлык для { $n } цепочки
        [few] Папка или ярлык для { $n } цепочек
        [many] Папка или ярлык для { $n } цепочек
       *[other] Папка или ярлык для { $n } цепочки
    }
palette-move-to = Переместить в…
palette-label = Ярлык…
palette-hide-images = Скрыть изображения в режиме чтения
palette-show-images = Показать изображения в режиме чтения
palette-snooze = Отложить…
palette-all-inboxes = Все входящие
# Beside an account's row, dimmed.
palette-account = Аккаунт
# The last row while typing; $words is what was typed.
palette-search-mail = Искать в почте «{ $words }»
palette-inbox = Входящие
palette-spam = Спам
palette-new-folder = Новая папка…
palette-new-label = Новый ярлык…
# Group headings, shown in capitals.
palette-head-conversation = Эта цепочка
palette-head-commands = Команды
palette-head-go-to = Перейти
palette-head-mail = Почта
palette-head-recent = Недавние
palette-head-move-to = Переместить в
palette-head-everywhere = Везде
# The badge before the field in Move to.
palette-move-to-badge = Переместить в
palette-nowhere = Пока некуда переместить.
palette-no-matches = Ничего не найдено
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Переместить
palette-enter-open = Открыть
palette-enter-search = Искать
palette-enter-run = Выполнить
palette-hint-navigate = Навигация
palette-hint-commands = Команды
palette-hint-close = Закрыть

menu-message-view-source = Показать исходник (.eml)
palette-view-source = Показать исходное сообщение (.eml)
palette-copy-source = Копировать исходное сообщение (.eml)
