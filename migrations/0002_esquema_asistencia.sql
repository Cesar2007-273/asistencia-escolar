-- =========================================================
-- Migración 0002: Adaptación al modelo del Tecnológico de Chicontepec
-- Conserva los datos existentes de la tabla `alumnos`
-- =========================================================

-- 1. Limpiar tablas preliminares del esquema anterior que aún no se usan
-- (No se toca `alumnos` para conservar los 3 registros ya insertados)
DROP TABLE IF EXISTS asistencias CASCADE;
DROP TABLE IF EXISTS inscripciones CASCADE;
DROP TABLE IF EXISTS grupos CASCADE;
DROP TABLE IF EXISTS grados CASCADE;
DROP TABLE IF EXISTS ciclos_escolares CASCADE;
DROP TABLE IF EXISTS usuarios CASCADE;

-- 2. Catálogo de Carreras (RF-02)
CREATE TABLE carreras (
    id BIGSERIAL PRIMARY KEY,
    clave VARCHAR(20) NOT NULL UNIQUE,
    nombre VARCHAR(150) NOT NULL,
    activa BOOLEAN NOT NULL DEFAULT TRUE
);

-- 3. Catálogo de Grupos (RF-02)
CREATE TABLE grupos (
    id BIGSERIAL PRIMARY KEY,
    nombre VARCHAR(20) NOT NULL,
    carrera_id BIGINT NOT NULL REFERENCES carreras(id) ON DELETE RESTRICT,
    activo BOOLEAN NOT NULL DEFAULT TRUE,
    UNIQUE (nombre, carrera_id)
);

-- 4. Catálogo de Materias (RF-02)
CREATE TABLE materias (
    id BIGSERIAL PRIMARY KEY,
    clave VARCHAR(30) NOT NULL UNIQUE,
    nombre VARCHAR(150) NOT NULL,
    carrera_id BIGINT NOT NULL REFERENCES carreras(id) ON DELETE RESTRICT,
    activa BOOLEAN NOT NULL DEFAULT TRUE
);

-- 5. Usuarios y Docentes con roles (RF-02, RF-15)
CREATE TABLE usuarios (
    id BIGSERIAL PRIMARY KEY,
    nombre VARCHAR(150) NOT NULL,
    correo VARCHAR(150) NOT NULL UNIQUE,
    rol VARCHAR(20) NOT NULL CHECK (rol IN ('ADMIN', 'DOCENTE', 'CONSULTA')),
    password_hash TEXT NOT NULL,
    activo BOOLEAN NOT NULL DEFAULT TRUE,
    creado_en TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 6. Periodos Escolares (RF-03)
CREATE TABLE periodos (
    id BIGSERIAL PRIMARY KEY,
    tipo VARCHAR(10) NOT NULL CHECK (tipo IN ('FEB_JUN', 'AGO_DIC')),
    anio INT NOT NULL CHECK (anio >= 2024),
    fecha_inicio DATE NOT NULL,
    fecha_fin DATE NOT NULL,
    activo BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE (tipo, anio),
    CHECK (fecha_fin >= fecha_inicio)
);

-- Índice parcial para garantizar a nivel BD que solo haya 1 periodo activo
CREATE UNIQUE INDEX idx_periodo_unico_activo
    ON periodos (activo)
    WHERE activo = TRUE;

-- 7. Evolución de la tabla `alumnos` existente (RF-01)
-- Mantiene `matricula` como el número de control único y agrega el contexto académico
ALTER TABLE alumnos
    ADD COLUMN IF NOT EXISTS carrera_id BIGINT REFERENCES carreras(id) ON DELETE RESTRICT,
    ADD COLUMN IF NOT EXISTS grupo_id BIGINT REFERENCES grupos(id) ON DELETE RESTRICT,
    ADD COLUMN IF NOT EXISTS semestre SMALLINT CHECK (semestre BETWEEN 1 AND 12),
    ADD COLUMN IF NOT EXISTS turno VARCHAR(20) CHECK (turno IN ('MATUTINO', 'VESPERTINO')),
    ADD COLUMN IF NOT EXISTS modalidad VARCHAR(20) CHECK (modalidad IN ('ESCOLARIZADA', 'MIXTA', 'SABATINA'));

-- 8. Asignaciones Académicas: Materia + Docente + Grupo + Periodo (RF-02)
CREATE TABLE asignaciones (
    id BIGSERIAL PRIMARY KEY,
    materia_id BIGINT NOT NULL REFERENCES materias(id) ON DELETE RESTRICT,
    docente_id BIGINT NOT NULL REFERENCES usuarios(id) ON DELETE RESTRICT,
    grupo_id BIGINT NOT NULL REFERENCES grupos(id) ON DELETE RESTRICT,
    periodo_id BIGINT NOT NULL REFERENCES periodos(id) ON DELETE RESTRICT,
    activa BOOLEAN NOT NULL DEFAULT TRUE,
    UNIQUE (materia_id, docente_id, grupo_id, periodo_id)
);

-- 9. Sesiones de Clase en Vivo (RF-04, RF-05)
CREATE TABLE sesiones_clase (
    id BIGSERIAL PRIMARY KEY,
    asignacion_id BIGINT NOT NULL REFERENCES asignaciones(id) ON DELETE RESTRICT,
    fecha DATE NOT NULL DEFAULT (CURRENT_TIMESTAMP AT TIME ZONE 'America/Mexico_City')::DATE,
    hora_apertura TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    hora_cierre TIMESTAMPTZ,
    estado VARCHAR(15) NOT NULL DEFAULT 'ABIERTA' CHECK (estado IN ('ABIERTA', 'CERRADA')),
    secreto_sesion VARCHAR(64) NOT NULL,
    codigo_corto VARCHAR(10) NOT NULL
);

CREATE INDEX idx_sesiones_asignacion_estado ON sesiones_clase (asignacion_id, estado);

-- 10. Registros de Asistencia con Contexto Congelado (RF-07, RF-08, RF-10)
CREATE TABLE asistencias (
    id BIGSERIAL PRIMARY KEY,
    sesion_id BIGINT NOT NULL REFERENCES sesiones_clase(id) ON DELETE RESTRICT,
    alumno_id BIGINT NOT NULL REFERENCES alumnos(id) ON DELETE RESTRICT,
    numero_control VARCHAR(30) NOT NULL,
    fecha DATE NOT NULL,
    hora_registro TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    tipo VARCHAR(15) NOT NULL DEFAULT 'QR' CHECK (tipo IN ('QR', 'MANUAL', 'RETARDO')),
    -- Contexto congelado al momento del registro (RF-07)
    carrera_nombre VARCHAR(150) NOT NULL,
    grupo_nombre VARCHAR(20) NOT NULL,
    semestre SMALLINT NOT NULL,
    turno VARCHAR(20) NOT NULL,
    modalidad VARCHAR(20) NOT NULL,
    materia_nombre VARCHAR(150) NOT NULL,
    docente_nombre VARCHAR(150) NOT NULL,
    periodo_etiqueta VARCHAR(30) NOT NULL,
    -- Auditoría de correcciones manuales (RF-10)
    nota TEXT,
    modificado_por_id BIGINT REFERENCES usuarios(id) ON DELETE SET NULL,
    -- Regla de integridad: 1 registro por alumno y sesión (RF-08)
    UNIQUE (sesion_id, numero_control)
);

-- Índices requeridos para consultas rápidas de dashboard e historial (Sección 4)
CREATE INDEX idx_asistencias_control_fecha ON asistencias (numero_control, fecha);
CREATE INDEX idx_asistencias_sesion ON asistencias (sesion_id);
CREATE INDEX idx_asistencias_periodo_carrera_grupo ON asistencias (periodo_etiqueta, carrera_nombre, grupo_nombre);

-- 11. Bitácora de acciones sensibles (RF-15)
CREATE TABLE bitacora (
    id BIGSERIAL PRIMARY KEY,
    usuario_id BIGINT REFERENCES usuarios(id) ON DELETE SET NULL,
    accion VARCHAR(80) NOT NULL,
    detalle TEXT NOT NULL,
    creado_en TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 12. Datos iniciales de Periodos Escolares (2024 - 2027) (RF-03)
INSERT INTO periodos (tipo, anio, fecha_inicio, fecha_fin, activo) VALUES
    ('FEB_JUN', 2024, '2024-02-01', '2024-06-30', FALSE),
    ('AGO_DIC', 2024, '2024-08-01', '2024-12-20', FALSE),
    ('FEB_JUN', 2025, '2025-02-01', '2025-06-30', FALSE),
    ('AGO_DIC', 2025, '2025-08-01', '2025-12-20', FALSE),
    ('FEB_JUN', 2026, '2026-02-01', '2026-06-30', FALSE),
    ('AGO_DIC', 2026, '2026-08-01', '2026-12-20', TRUE),
    ('FEB_JUN', 2027, '2027-02-01', '2027-06-30', FALSE),
    ('AGO_DIC', 2027, '2027-12-20', '2027-12-20', FALSE)
ON CONFLICT (tipo, anio) DO NOTHING;