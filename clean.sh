 rm -f workflow2.db
 lsof -ti :9999 | xargs kill -9 2>/dev/null
 lsof -ti :9997 | xargs kill -9 2>/dev/null