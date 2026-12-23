---
schema_version: 1
type: postmortem
title: "Atraso no lote noturno (simulação)"
created_at: "2026-01-11T08:00:00Z"
updated_at: "2026-01-11T08:00:00Z"
tags:
  - incident
  - fictitious
---

## Impacto
A simulação fictícia atrasou a atualização do painel.

## Linha do tempo
Execução de teste excedeu a janela esperada.

## Causas
Concorrência insuficiente no worker de laboratório.

## Ações
Adicionar métrica de fila e teste de regressão.
