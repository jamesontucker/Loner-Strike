/** "UpperTunnel" -> "Upper Tunnel", "CTSpawn" -> "CT Spawn" */
export const placeWords = (n: string) => n.replace(/_/g, " ").replace(/([a-z0-9])([A-Z])/g, "$1 $2").replace(/([A-Z]+)([A-Z][a-z])/g, "$1 $2");
