ARCHIVO="/app/scripts/registro_agente_${AGENT_IP}.txt"
echo "[$(date +'%H:%M:%S')] [PARALELO] Encendiendo aire acondicionado a 22°C" >> $ARCHIVO
sleep 7
echo "[$(date +'%H:%M:%S')] Clima configurado." >> $ARCHIVO