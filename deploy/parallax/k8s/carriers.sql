INSERT INTO carriers (name, country, upstream_addr, online)
VALUES ('home', 'ID', '127.0.0.1:1081', TRUE)
ON CONFLICT (name) DO NOTHING;
