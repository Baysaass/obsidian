-- First family members and their logins (both admins).
-- Only argon2id hashes are stored here; the passwords were handed over separately.
-- Change a password later from Settings → Profile, or reset it with:
--   cargo run -- create-user <username> <nickname>

INSERT INTO members (id, name, role, role_label, color) VALUES
    ('osokhbayar', 'Өсөхбаяр', 'owner', 'Админ', 'primary'),
    ('amgalan',    'Амгалан',  'owner', 'Админ', 'success')
ON CONFLICT (id) DO NOTHING;

INSERT INTO users (username, nickname, password_hash, member_id, role) VALUES
    ('osokhbayar', 'Өсөхбаяр', '$argon2id$v=19$m=19456,t=2,p=1$BzXiO4Rz4wTtb/KzBwL+kQ$bV4NegbO7fuBVdZjvdveMCJQwb0NaFHwV95ZzfjCXlw', 'osokhbayar', 'owner'),
    ('amgalan',    'Амгалан',  '$argon2id$v=19$m=19456,t=2,p=1$E+40gRsvnxx9GX/9dnHYOA$Dav0uhXTpGuNEwt+/y4mZ6Gu3MB5fKQcqCq/djY0kSg', 'amgalan',    'owner')
ON CONFLICT (username) DO NOTHING;
