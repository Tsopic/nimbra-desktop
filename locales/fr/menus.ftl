# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = À propos de Nimbra
menu-app-check-for-updates = Rechercher les mises à jour…
menu-app-settings = Réglages…
menu-app-hide-nimbra = Masquer Nimbra
menu-app-hide-others = Masquer les autres
menu-app-show-all = Tout afficher
menu-app-quit-nimbra = Quitter Nimbra

menu-file = Fichier
menu-file-new-message = Nouveau message
menu-file-check-for-mail = Relever le courrier
menu-file-print-conversation = Imprimer la conversation…
menu-file-print-this-message = Imprimer ce message…
menu-file-close-window = Fermer la fenêtre

menu-edit = Édition
menu-edit-cut = Couper
menu-edit-copy = Copier
menu-edit-paste = Coller
menu-edit-select-all = Tout sélectionner
menu-edit-find-mail = Rechercher dans le courrier
menu-edit-command-palette = Palette de commandes…

menu-view = Présentation
menu-view-show-or-hide-sidebar = Afficher ou masquer la barre latérale
menu-view-show-or-hide-list = Afficher ou masquer la liste
menu-view-original-formatting-or-reader = Mise en forme originale ou mode lecture
menu-view-default-text-size = Taille du texte par défaut
menu-view-bigger-text = Agrandir le texte
menu-view-smaller-text = Réduire le texte
menu-view-actual-size = Taille réelle
menu-view-zoom-in = Zoom avant
menu-view-zoom-out = Zoom arrière

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Apparence
menu-appearance-system = Système
menu-appearance-light = Clair
menu-appearance-dark = Sombre
menu-appearance-switch-light-and-dark = Basculer entre clair et sombre

menu-message = Message
menu-message-reply = Répondre
menu-message-reply-all = Répondre à tous
menu-message-forward = Transférer
menu-message-forward-as-attachment = Transférer en pièce jointe
menu-message-mark-done = Marquer comme terminé
menu-message-mark-read-or-unread = Marquer comme lu ou non lu
menu-message-star = Suivre
menu-message-snooze = Reporter…
menu-message-move-to = Déplacer vers…
menu-message-move-to-trash = Placer dans la corbeille
menu-message-report-spam = Signaler comme spam
menu-message-undo = Annuler

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Fenêtre
menu-window-minimize = Placer dans le Dock
menu-window-close-window = Fermer la fenêtre

menu-window-button-minimize = Réduire
menu-window-button-maximize = Maximiser
menu-window-button-restore = Restaurer

menu-help = Aide
menu-help-report-a-problem = Signaler un problème…
menu-help-keyboard-shortcuts = Raccourcis clavier
menu-help-release-notes = Notes de version
menu-help-diagnostics = Diagnostic…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Nouveau message
menu-dock-inbox = Boîte de réception
menu-dock-starred = Suivis
menu-dock-snoozed = Reportés
menu-dock-drafts = Brouillons
menu-dock-sent = Envoyés

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Tapez une commande, une boîte ou des mots à rechercher
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Dossier ou libellé
        [one] Dossier ou libellé
       *[other] Dossier ou libellé pour { $n } conversations
    }
palette-move-to = Déplacer vers…
palette-label = Libellé…
palette-hide-images = Masquer les images en mode lecture
palette-show-images = Afficher les images en mode lecture
palette-snooze = Reporter…
palette-all-inboxes = Toutes les boîtes de réception
# Beside an account's row, dimmed.
palette-account = Compte
# The last row while typing; $words is what was typed.
palette-search-mail = Rechercher « { $words } » dans le courrier
palette-inbox = Boîte de réception
palette-spam = Spam
palette-new-folder = Nouveau dossier…
palette-new-label = Nouveau libellé…
# Group headings, shown in capitals.
palette-head-conversation = Cette conversation
palette-head-commands = Commandes
palette-head-go-to = Aller à
palette-head-mail = Courrier
palette-head-recent = Récents
palette-head-move-to = Déplacer vers
palette-head-everywhere = Partout
# The badge before the field in Move to.
palette-move-to-badge = Déplacer vers
palette-nowhere = Aucun endroit où déplacer ceci pour l’instant.
palette-no-matches = Aucun résultat
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Déplacer
palette-enter-open = Ouvrir
palette-enter-search = Rechercher
palette-enter-run = Exécuter
palette-hint-navigate = Naviguer
palette-hint-commands = Commandes
palette-hint-close = Fermer

menu-message-view-source = Afficher la source (.eml)
palette-view-source = Afficher le message brut (.eml)
palette-copy-source = Copier le message brut (.eml)
