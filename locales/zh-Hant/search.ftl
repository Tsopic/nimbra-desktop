# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = 最近搜尋
search-tips = 搜尋技巧
search-people = 聯絡人
search-conversations = 對話

# Empties the list of recent searches.
search-clear-recent = 全部清除
search-forget-recent = 從最近搜尋中移除

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = 來自某人
search-tip-cc = 副本給某人
search-tip-bcc = 密件副本給某人
search-tip-attachment = 含有附件
search-tip-unread = 僅限未讀
search-tip-week = 過去一週

# The first row once something is typed. { $query } is what was typed.
search-all-results = 「{ $query }」的所有結果
# Tooltip on a person found.
search-person-tip = 與此人往來的所有郵件

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = 查看「{ $query }」的 1 個結果
search-see-count =
    { $n ->
       *[other] 查看「{ $query }」的全部 { $count } 個結果
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
       *[other] 查看「{ $query }」的全部約 { $count } 個結果
    }
search-see-all = 查看「{ $query }」的所有結果

search-nothing-yet = 這裡還沒有任何內容。按下 Return 鍵即可搜尋整個 Gmail。
# The accounts searched: all of them, or one (an address).
search-all-accounts = 所有帳號
search-searching = 正在搜尋 Gmail
search-clear = 清除

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = 瀏覽
search-hint-open = 打開
search-hint-account = 帳號
search-hint-close = 關閉
search-trash-and-spam = 垃圾桶和垃圾郵件
search-trash-and-spam-tip = 也搜尋垃圾桶和垃圾郵件
