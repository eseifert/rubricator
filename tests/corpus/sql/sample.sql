-- A sample that tries the corners of SQL.
/* A block
   comment */
CREATE TABLE IF NOT EXISTS "users" (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name VARCHAR(255) NOT NULL DEFAULT 'it''s',
    score DECIMAL(10, 2) CHECK (score >= 0.5),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

INSERT INTO users (name, score) VALUES ('Alice', 1.5e3), ('Bob', -2);

SELECT u.id, COUNT(*) AS n, MAX(score) / 2 AS half, `quoted`
FROM users u
LEFT OUTER JOIN orders o ON o.user_id = u.id AND o.total <> 0
WHERE u.name LIKE 'A%' OR u.id IN (SELECT id FROM vip WHERE x IS NOT NULL)
GROUP BY u.id
HAVING COUNT(*) > 1
ORDER BY n DESC NULLS LAST
LIMIT 10 OFFSET :offset;

UPDATE users SET score = score + @bonus WHERE id = $1;
DELETE FROM users WHERE name = E'esc\'aped';
WITH RECURSIVE t(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM t WHERE n < 5) SELECT * FROM t;
