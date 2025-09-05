import pandas as pd

# Nom du fichier d'entrée et sortie
input_file = "data/spam_ascii.csv"
output_file = "data/spam_ascii_min.csv"

# Lire le CSV
df = pd.read_csv(input_file, dtype=str)  # dtype=str pour garder tout en texte

# Tout mettre en minuscules
df = df.applymap(lambda x: x.lower() if isinstance(x, str) else x)

# Sauvegarder le CSV
df.to_csv(output_file, index=False)

print(f"Fichier sauvegardé : {output_file}")
