ALTER TABLE alumnos DROP CONSTRAINT IF EXISTS alumnos_turno_check;
ALTER TABLE alumnos ADD CONSTRAINT alumnos_turno_check CHECK (turno IN ('MATUTINO', 'VESPERTINO', 'SABATINO'));