ARCHIVO="/app/scripts/registro_agente_${AGENT_IP}.txt"
echo "[$(date +'%H:%M:%S')] [PARALELO] Encendiendo luces del living y pasillo..." >> $ARCHIVO
sleep 7
echo "[$(date +'%H:%M:%S')] Luces listas." >> $ARCHIVO