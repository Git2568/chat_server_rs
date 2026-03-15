cd ../

sqlx migrate run --database-url postgres://rchat_admin:root@localhost:5432/chat_db

pause