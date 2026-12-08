-- =========================================================
-- Asistencia Escolar
-- Migracion inicial: 0001_initial_schema.sql
-- =========================================================

CREATE TABLE ciclos_escolares (
    id BIGSERIAL PRIMARY KEY,
    nombre VARCHAR(30) NOT NULL UNIQUE,
    fecha_inicio DATE NOT NULL,
    fecha_fin DATE NOT NULL,
    activo BOOLEAN NOT NULL DEFAULT TRUE,

    CONSTRAINT chk_ciclo_fechas
        CHECK (fecha_fin >= fecha_inicio)
);

CREATE TABLE grados (
    id BIGSERIAL PRIMARY KEY,
    nombre VARCHAR(50) NOT NULL,
    nivel VARCHAR(50) NOT NULL,

    CONSTRAINT uq_grado_nombre_nivel
        UNIQUE (nombre, nivel)
);

CREATE TABLE alumnos (
    id BIGSERIAL PRIMARY KEY,
    matricula VARCHAR(30) NOT NULL UNIQUE,
    nombre VARCHAR(100) NOT NULL,
    apellido_paterno VARCHAR(100) NOT NULL,
    apellido_materno VARCHAR(100),
    fecha_nacimiento DATE,
    activo BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE usuarios (
    id BIGSERIAL PRIMARY KEY,
    nombre VARCHAR(150) NOT NULL,
    email VARCHAR(255) NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    rol VARCHAR(30) NOT NULL,
    activo BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT chk_usuario_rol
        CHECK (rol IN ('admin', 'director', 'docente', 'auxiliar'))
);

CREATE TABLE grupos (
    id BIGSERIAL PRIMARY KEY,
    nombre VARCHAR(20) NOT NULL,
    grado_id BIGINT NOT NULL REFERENCES grados(id),
    ciclo_escolar_id BIGINT NOT NULL REFERENCES ciclos_escolares(id),

    CONSTRAINT uq_grupo_grado_ciclo
        UNIQUE (nombre, grado_id, ciclo_escolar_id),

    CONSTRAINT uq_grupo_id_ciclo
        UNIQUE (id, ciclo_escolar_id)
);

CREATE TABLE inscripciones (
    id BIGSERIAL PRIMARY KEY,
    alumno_id BIGINT NOT NULL REFERENCES alumnos(id),
    grupo_id BIGINT NOT NULL,
    ciclo_escolar_id BIGINT NOT NULL,
    fecha_inscripcion DATE NOT NULL DEFAULT CURRENT_DATE,
    estatus VARCHAR(20) NOT NULL DEFAULT 'activo',

    CONSTRAINT fk_inscripcion_grupo_ciclo
        FOREIGN KEY (grupo_id, ciclo_escolar_id)
        REFERENCES grupos(id, ciclo_escolar_id),

    CONSTRAINT uq_inscripcion_alumno_ciclo
        UNIQUE (alumno_id, ciclo_escolar_id),

    CONSTRAINT chk_inscripcion_estatus
        CHECK (estatus IN ('activo', 'baja', 'traslado'))
);

CREATE TABLE asistencias (
    id BIGSERIAL PRIMARY KEY,
    inscripcion_id BIGINT NOT NULL REFERENCES inscripciones(id),
    fecha DATE NOT NULL,
    estado VARCHAR(20) NOT NULL,
    observaciones TEXT,
    usuario_id BIGINT REFERENCES usuarios(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT uq_asistencia_inscripcion_fecha
        UNIQUE (inscripcion_id, fecha),

    CONSTRAINT chk_asistencia_estado
        CHECK (estado IN ('presente', 'falta', 'retardo', 'justificante'))
);

-- Índices para consultas frecuentes
CREATE INDEX idx_inscripciones_grupo
    ON inscripciones(grupo_id);

CREATE INDEX idx_asistencias_fecha
    ON asistencias(fecha);

CREATE INDEX idx_asistencias_inscripcion
    ON asistencias(inscripcion_id);

CREATE INDEX idx_grupos_ciclo
    ON grupos(ciclo_escolar_id);
