CREATE INDEX IF NOT EXISTS idx_alumnos_matricula_upper
    ON alumnos (UPPER(TRIM(matricula)));

CREATE INDEX IF NOT EXISTS idx_alumnos_grupo_carrera
    ON alumnos (grupo_id, carrera_id);

CREATE INDEX IF NOT EXISTS idx_asistencias_sesion_alumno
    ON asistencias (sesion_id, alumno_id);

CREATE INDEX IF NOT EXISTS idx_asistencias_reportes
    ON asistencias (fecha DESC, periodo_etiqueta, materia_nombre, grupo_nombre);