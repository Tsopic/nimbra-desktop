# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = 最近
search-tips = 搜索技巧
search-people = 联系人
search-conversations = 对话

# Empties the list of recent searches.
search-clear-recent = 全部清除
search-forget-recent = 从最近中移除

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = 来自某人
search-tip-cc = 抄送给某人
search-tip-bcc = 密送给某人
search-tip-attachment = 带有附件
search-tip-unread = 仅限未读
search-tip-week = 最近一周

# The first row once something is typed. { $query } is what was typed.
search-all-results = “{ $query }”的所有结果
# Tooltip on a person found.
search-person-tip = 与其往来的所有邮件

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = 查看“{ $query }”的 1 个结果
search-see-count =
    { $n ->
       *[other] 查看“{ $query }”的全部 { $count } 个结果
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
       *[other] 查看“{ $query }”的全部约 { $count } 个结果
    }
search-see-all = 查看“{ $query }”的所有结果

search-nothing-yet = 这里还没有内容。按回车键搜索整个 Gmail。
# The accounts searched: all of them, or one (an address).
search-all-accounts = 所有账户
search-searching = 正在搜索 Gmail
search-clear = 清除

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = 导航
search-hint-open = 打开
search-hint-account = 账户
search-hint-close = 关闭
search-trash-and-spam = 废纸篓和垃圾邮件
search-trash-and-spam-tip = 也搜索废纸篓和垃圾邮件
