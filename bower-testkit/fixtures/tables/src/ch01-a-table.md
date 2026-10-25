# A table

<!-- bower repo="tables" step="readme" file="README.md" msg="docs: a readme" -->

```markdown
# tables
```

A table against one bot.

```bowery
mode: play
seat: 0
players:
  - { seat: 0, name: You, stack: 10000 }
  - { seat: 1, name: Bot, stack: 10000, bot: tight_aggressive }
table: { stakes: { small_blind: 50, big_blind: 100 } }
```
