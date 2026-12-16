# Stage 01 — Discovery Decisions

## 1. Deployment Topology (Resolved)
- **Princípio:** Offline-first não pode impedir client-server.
- **Dois modos:**
  1. **Modo Solo (Dispositivo único):** Praticante individual, banco local completo, 100% funcional sem rede.
  2. **Modo com Servidor (Client-server):** Servidor central + clientes desktop (`gpui-kit`) com suporte offline/sync.
- **Caminho de migração:** O usuário começa no Modo Solo e pode migrar seus dados para o Modo Client-server sem reescrever ou perder histórico.
- **Implicação arquitetural:** A UI (`gpui-kit`) fala com uma interface/contrato único (abstração de repositório/serviço), nunca acoplada diretamente a SQLite local ou HTTP remoto.

## 2. Domain Scope & Terminology (Resolved)
- **Termo canônico:** `Client` (label de UI configurável em Preferências).
- **Módulos do núcleo (v1):**
  1. **Clientes (`Client`):** cadastro, contatos de emergência, histórico.
  2. **Agenda (`Appointment`):** horários, recorrência, status da sessão, **compatível com Google Calendar** (envia apenas horário + título genérico/personalizado, ex.: `"Atendimento"`, sem dados de `Client`).
  3. **Prontuário / Evolução (`Session`):** notas estruturadas e evolução cronológica.
  4. **Laudos / Anexos (`Attachment`):** documentos e laudos imutáveis.
  5. **Financeiro:** controle de pagamentos por sessão ou pacote.
- **Fora de escopo (v1):** Telehealth (videochamada integrada) e Portal do Paciente.

## 3. Persistence & Security Model (Resolved)
- **Zero-knowledge unificado:** Mesmo modelo de segurança no Modo Solo e no Modo Client-Server.
- **Cliente:** Deriva chave mestre (Argon2id) e criptografa dados clínicos localmente (ex.: SQLCipher / AES-256-GCM para anexos).
- **Servidor (Client-Server):** Cego ao texto clínico (armazena apenas blobs/envelopes criptografados + metadados estruturais mínimos para agenda/cobrança).
- **Migração:** Como o cliente já criptografa na origem, migrar do Modo Solo para Client-Server consiste em sincronizar os envelopes criptografados + metadados estruturais.

## 4. Modularity (Resolved)
- **Sem plugins dinâmicos executáveis:** evita vetor de execução de código arbitrário no cliente zero-knowledge.
- **Regras regionais/profissionais:** perfis declarativos (dados/configuração validados: CFP, moeda, idioma, retenção).
- **Templates clínicos:** schemas em Markdown/texto estruturado editáveis pelo usuário.
- **Idioma:** seleção obrigatória no primeiro start.
