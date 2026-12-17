# Estado vi (vietnamita)

Hecho y validado:
- ui/src/i18n/populations/vi.json (278 claves; generado con tools/translate/vi/mkpop.py desde pop.txt)

Pendiente (orden): traits, gwas, effects, defences, texts, fda, origins, README.vi.md, conditions, places, locales/vi.json.
Verificado tras el reinicio de las 17:02: no hay otros ficheros vi en el repo.
- traits(50), gwas(43), effects(7), defences(8), texts(12) hechos y validados con chk.py
- fda(328) hecho; nombres de fármacos en INN sin traducir (salvo sales/conjunciones)
- origins/vi.tsv (83) hecho
- README.vi.md hecho (rutas tauri.cmd correctas)

## Método para locales/vi.json (33 trozos)
- `python -I -X utf8 tools/translate/vi/split.py` ya creó tools/translate/vi/ui/in_NN.txt (idx TAB clave TAB texto, `\n` literal = salto) y keys.json. NO volver a ejecutarlo si en.json no cambió claves (cambiaría los índices); si cambia, comparar por claves.
- Se traduce cada in_NN.txt a ui/out_NN.txt (idx TAB traducción; mismos idx; sin tabuladores). Solo `_other` en plurales (vi); `_one` con hermano `_other` no está en los trozos.
- `python -I -X utf8 tools/translate/vi/mergeui.py` valida marcadores y escribe ui/src/i18n/locales/vi.json (CRLF) cuando están todos; `--force` escribe aunque falten (rellena con inglés).
- Glosario: Sức khỏe, Thuốc, Nguy cơ đa gen, Đặc điểm, Nguồn gốc tổ tiên, Các quần thể cổ đại, Nhóm đơn bội, Cơ sở dữ liệu, Biến thể, Alen, Bộ gen, Phép nội suy, Neanderthal/Denisovan.
## Trozos de interfaz hechos:
in_00 hecho
in_01 hecho
in_02 hecho
in_03 hecho
in_04 hecho
in_05 hecho
in_06 hecho
in_07 hecho
in_08 hecho
in_09 hecho
in_10 hecho
in_11 hecho
in_12 hecho
in_13 hecho
in_14 hecho
in_15 hecho
in_16 hecho
in_17 hecho
in_18 hecho
in_19 hecho
in_20 hecho
in_21 hecho
in_22 hecho
in_23 hecho
in_24 hecho
in_25 hecho
in_26 hecho
in_27 hecho
in_28 hecho
in_29 hecho
in_30 hecho
in_31 hecho
- locales/vi.json COMPLETO (4549 claves traducidas, solo _other en plurales; validado). Pendiente: conditions (7771 nombres) y places (3455), a cargo de otro subagente según coordinador.
