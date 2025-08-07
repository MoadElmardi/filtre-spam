import pandas as pd

# Charger le fichier contenant les guillemets
df = pd.read_csv("data/spam_ascii_quoted.csv")

# Supprimer tous les guillemets de chaque message
df["ascii_message"] = df["ascii_message"].apply(lambda x: x.replace('"', ''))

# Sauvegarder le résultat dans un nouveau fichier
df.to_csv("data/spam_ascii_clean.csv", index=False)

print("Fichier 'spam_ascii_clean.csv' généré sans guillemets.")
