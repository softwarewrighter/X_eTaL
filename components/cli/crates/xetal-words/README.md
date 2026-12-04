# xetal-words

A command line split into words as a POSIX shell splits it (blanks
separate words; single quotes keep everything; double quotes keep all
but `\"` and `\\`; a backslash outside quotes keeps the next
character), and a name quoted so it splits back to one word. The
browser terminal's shell (`xetal-shell`) splits what is typed at its
prompt with it.
