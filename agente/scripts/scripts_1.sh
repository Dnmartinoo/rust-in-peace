# script_1.sh
#!/bin/bash
echo 'Script 1: Iniciando procesamiento de datos'
mkdir -p 'datos_procesados'
echo 'dato1,valor1' > datos_procesados/output.csv
echo 'dato2,valor2' >> datos_procesados/output.csv
sleep 5
echo 'Script 1: CSV generado correctamente'