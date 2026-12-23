---
schema_version: 1
type: decision
title: "Usar PostgreSQL no serviço de ledger"
created_at: "2026-01-06T14:00:00Z"
updated_at: "2026-01-06T14:00:00Z"
project: "orbit-ledger"
status: accepted
tags:
  - storage
---

## Contexto
O serviço fictício precisa de transações relacionais e integridade referencial.

## Decisão
Usar PostgreSQL.

## Consequências
Operação exige migrações versionadas e testes de integração.
