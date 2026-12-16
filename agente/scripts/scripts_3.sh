# script_reporte.sh
#!/bin/bash
echo 'Generando reporte final'
mkdir -p 'reportes'
echo "Reporte generado: $(date)" > reportes/reporte.txt
echo "Backups disponibles:" >> reportes/reporte.txt
ls backups/ 2>/dev/null >> reportes/reporte.txt || echo 'Sin backups' >> reportes/reporte.txt
sleep 4
echo 'Reporte guardado en reportes/reporte.txt'