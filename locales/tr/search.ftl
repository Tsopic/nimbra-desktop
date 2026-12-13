# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = SON ARAMALAR
search-tips = ARAMA İPUÇLARI
search-people = KİŞİLER
search-conversations = GÖRÜŞMELER

# Empties the list of recent searches.
search-clear-recent = Tümünü temizle
search-forget-recent = Son aramalardan kaldır

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Birinden gelen
search-tip-cc = Birine bilgi olarak gönderilen
search-tip-bcc = Birine gizli olarak gönderilen
search-tip-attachment = Ekli olanlar
search-tip-unread = Yalnızca okunmamışlar
search-tip-week = Son bir haftadan

# The first row once something is typed. { $query } is what was typed.
search-all-results = “{ $query }” için tüm sonuçlar
# Tooltip on a person found.
search-person-tip = Bu kişiyle yazışılan tüm postalar

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = “{ $query }” için 1 sonucu gör
search-see-count =
    { $n ->
        [one] “{ $query }” için { $count } sonucun tümünü gör
       *[other] “{ $query }” için { $count } sonucun tümünü gör
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] “{ $query }” için yaklaşık { $count } sonucun tümünü gör
       *[other] “{ $query }” için yaklaşık { $count } sonucun tümünü gör
    }
search-see-all = “{ $query }” için tüm sonuçları gör

search-nothing-yet = Burada henüz bir şey yok. Gmail’in tamamında aramak için Return tuşuna basın.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Tüm hesaplar
search-searching = Gmail’de aranıyor
search-clear = Temizle

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Gezin
search-hint-open = Aç
search-hint-account = Hesap
search-hint-close = Kapat
search-trash-and-spam = Çöp kutusu ve spam
search-trash-and-spam-tip = Çöp kutusunda ve spamde de ara
