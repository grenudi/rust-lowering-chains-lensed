-- A subject records are about: what it is (a subject of that id is replaced) - a part of the crate, or a question
-- about it.
-- --id    string   a-short-name
-- --name  string   what it is called
-- --what  string   what it covers, in a line
DELETE FROM subjects WHERE id = $id;
INSERT INTO subjects (id, name, what) VALUES ($id, $name, $what);
