# script_2.sh
#!/bin/bash
echo 'Script 2: Comprimiendo archivos'
mkdir -p 'backups'
tar -czf backups/backup_$(date +%Y%m%d_%H%M%S).tar.gz datos_procesados/ 2>/dev/null || echo 'Nada que comprimir aun'
sleep 8
echo 'Script 2: Backup completado'