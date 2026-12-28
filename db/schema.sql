-- shinonome の db/schema.rb から scripts/dump-schema.sh で作った。手で編集しない。
--
-- PostgreSQL database dump
--



SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET transaction_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

SET default_tablespace = '';

SET default_table_access_method = heap;

--
-- Name: active_storage_attachments; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.active_storage_attachments (
    id bigint NOT NULL,
    name character varying NOT NULL,
    record_type character varying NOT NULL,
    record_id bigint NOT NULL,
    blob_id bigint NOT NULL,
    created_at timestamp without time zone NOT NULL
);


--
-- Name: active_storage_attachments_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.active_storage_attachments_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: active_storage_attachments_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.active_storage_attachments_id_seq OWNED BY public.active_storage_attachments.id;


--
-- Name: active_storage_blobs; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.active_storage_blobs (
    id bigint NOT NULL,
    key character varying NOT NULL,
    filename character varying NOT NULL,
    content_type character varying,
    metadata text,
    service_name character varying NOT NULL,
    byte_size bigint NOT NULL,
    checksum character varying,
    created_at timestamp without time zone NOT NULL
);


--
-- Name: active_storage_blobs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.active_storage_blobs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: active_storage_blobs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.active_storage_blobs_id_seq OWNED BY public.active_storage_blobs.id;


--
-- Name: active_storage_variant_records; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.active_storage_variant_records (
    id bigint NOT NULL,
    blob_id bigint NOT NULL,
    variation_digest character varying NOT NULL
);


--
-- Name: active_storage_variant_records_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.active_storage_variant_records_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: active_storage_variant_records_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.active_storage_variant_records_id_seq OWNED BY public.active_storage_variant_records.id;


--
-- Name: admin_mail_secrets; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.admin_mail_secrets (
    id bigint NOT NULL,
    worker_id bigint NOT NULL,
    email text NOT NULL,
    subject text NOT NULL,
    body text NOT NULL,
    cc_flag integer,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: admin_mail_secrets_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.admin_mail_secrets_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: admin_mail_secrets_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.admin_mail_secrets_id_seq OWNED BY public.admin_mail_secrets.id;


--
-- Name: ar_internal_metadata; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.ar_internal_metadata (
    key character varying NOT NULL,
    value character varying,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: base_people; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.base_people (
    id bigint NOT NULL,
    person_id bigint NOT NULL,
    original_person_id bigint NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: base_people_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.base_people_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: base_people_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.base_people_id_seq OWNED BY public.base_people.id;


--
-- Name: bibclasses; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.bibclasses (
    id bigint NOT NULL,
    work_id bigint NOT NULL,
    name text NOT NULL,
    num text NOT NULL,
    note text,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: bibclasses_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.bibclasses_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: bibclasses_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.bibclasses_id_seq OWNED BY public.bibclasses.id;


--
-- Name: booktypes; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.booktypes (
    id bigint NOT NULL,
    name text NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: booktypes_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.booktypes_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: booktypes_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.booktypes_id_seq OWNED BY public.booktypes.id;


--
-- Name: charsets; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.charsets (
    id bigint NOT NULL,
    name text NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: charsets_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.charsets_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: charsets_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.charsets_id_seq OWNED BY public.charsets.id;


--
-- Name: compresstypes; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.compresstypes (
    id bigint NOT NULL,
    name text,
    extension text,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: compresstypes_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.compresstypes_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: compresstypes_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.compresstypes_id_seq OWNED BY public.compresstypes.id;


--
-- Name: editable_contents; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.editable_contents (
    id bigint NOT NULL,
    area_name character varying,
    key character varying,
    value text,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL,
    status character varying DEFAULT 'draft'::character varying NOT NULL,
    published_at timestamp(6) without time zone
);


--
-- Name: editable_contents_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.editable_contents_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: editable_contents_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.editable_contents_id_seq OWNED BY public.editable_contents.id;


--
-- Name: exec_commands; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.exec_commands (
    id bigint NOT NULL,
    command text,
    user_id bigint,
    separator integer,
    result jsonb,
    executed_at timestamp without time zone,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: exec_commands_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.exec_commands_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: exec_commands_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.exec_commands_id_seq OWNED BY public.exec_commands.id;


--
-- Name: file_encodings; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.file_encodings (
    id bigint NOT NULL,
    name text,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: file_encodings_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.file_encodings_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: file_encodings_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.file_encodings_id_seq OWNED BY public.file_encodings.id;


--
-- Name: filetypes; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.filetypes (
    id bigint NOT NULL,
    name text,
    extension text,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL,
    is_html boolean DEFAULT false NOT NULL,
    is_text boolean DEFAULT false NOT NULL,
    is_rtxt boolean DEFAULT false NOT NULL
);


--
-- Name: filetypes_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.filetypes_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: filetypes_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.filetypes_id_seq OWNED BY public.filetypes.id;


--
-- Name: kana_types; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.kana_types (
    id bigint NOT NULL,
    name text,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: kana_types_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.kana_types_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: kana_types_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.kana_types_id_seq OWNED BY public.kana_types.id;


--
-- Name: news_entries; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.news_entries (
    id bigint NOT NULL,
    published_on date,
    title text NOT NULL,
    body text NOT NULL,
    flag boolean DEFAULT false NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: news_entries_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.news_entries_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: news_entries_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.news_entries_id_seq OWNED BY public.news_entries.id;


--
-- Name: operation_logs; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.operation_logs (
    id bigint NOT NULL,
    user_id bigint,
    user_email character varying,
    action character varying NOT NULL,
    detail text,
    remote_ip character varying,
    created_at timestamp(6) without time zone NOT NULL
);


--
-- Name: operation_logs_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.operation_logs_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: operation_logs_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.operation_logs_id_seq OWNED BY public.operation_logs.id;


--
-- Name: original_book_secrets; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.original_book_secrets (
    id bigint NOT NULL,
    memo text DEFAULT ''::text NOT NULL,
    original_book_id bigint NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: original_book_secrets_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.original_book_secrets_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: original_book_secrets_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.original_book_secrets_id_seq OWNED BY public.original_book_secrets.id;


--
-- Name: original_books; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.original_books (
    id bigint NOT NULL,
    work_id bigint,
    title text NOT NULL,
    publisher text,
    first_pubdate text,
    input_edition text,
    proof_edition text,
    booktype_id bigint,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL,
    note text
);


--
-- Name: original_books_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.original_books_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: original_books_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.original_books_id_seq OWNED BY public.original_books.id;


--
-- Name: people; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.people (
    id bigint NOT NULL,
    last_name text NOT NULL,
    last_name_kana text NOT NULL,
    last_name_en text,
    first_name text,
    first_name_kana text,
    first_name_en text,
    born_on text,
    died_on text,
    copyright_flag boolean DEFAULT false NOT NULL,
    url text,
    description text,
    basename text,
    updated_by bigint,
    sortkey text,
    sortkey2 text,
    input_count integer,
    publish_count integer,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: people_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.people_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: people_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.people_id_seq OWNED BY public.people.id;


--
-- Name: person_secrets; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.person_secrets (
    id bigint NOT NULL,
    memo text DEFAULT ''::text NOT NULL,
    email text DEFAULT ''::text NOT NULL,
    person_id bigint NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: person_secrets_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.person_secrets_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: person_secrets_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.person_secrets_id_seq OWNED BY public.person_secrets.id;


--
-- Name: person_sites; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.person_sites (
    id bigint NOT NULL,
    person_id bigint NOT NULL,
    site_id bigint NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: person_sites_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.person_sites_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: person_sites_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.person_sites_id_seq OWNED BY public.person_sites.id;


--
-- Name: proofreads; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.proofreads (
    id bigint NOT NULL,
    work_id bigint NOT NULL,
    work_copy integer DEFAULT 0 NOT NULL,
    work_print integer DEFAULT 0 NOT NULL,
    proof_edition text,
    workfile_id bigint,
    address text,
    memo text,
    worker_id bigint,
    worker_kana text,
    worker_name text,
    email text,
    url text,
    person_id bigint NOT NULL,
    assign_status integer NOT NULL,
    order_status integer NOT NULL,
    deleted_at timestamp without time zone,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: proofreads_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.proofreads_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: proofreads_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.proofreads_id_seq OWNED BY public.proofreads.id;


--
-- Name: receipts; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.receipts (
    id bigint NOT NULL,
    title_kana text NOT NULL,
    title text NOT NULL,
    subtitle_kana text,
    subtitle text,
    collection_kana text,
    collection text,
    original_title text,
    kana_type_id text,
    first_appearance text,
    memo text,
    note text,
    copyright_flag boolean DEFAULT false NOT NULL,
    last_name_kana text NOT NULL,
    last_name text NOT NULL,
    last_name_en text,
    first_name_kana text,
    first_name text,
    first_name_en text,
    person_note text,
    worker_kana text NOT NULL,
    worker_name text NOT NULL,
    email text NOT NULL,
    url text,
    original_book_title text NOT NULL,
    publisher text NOT NULL,
    first_pubdate text NOT NULL,
    input_edition text NOT NULL,
    original_book_title2 text,
    publisher2 text,
    first_pubdate2 text,
    person_id bigint,
    worker_id bigint,
    work_id bigint,
    register_status integer DEFAULT 0 NOT NULL,
    original_book_note text,
    work_status_id bigint NOT NULL,
    started_on date NOT NULL,
    deleted_at timestamp without time zone,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: receipts_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.receipts_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: receipts_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.receipts_id_seq OWNED BY public.receipts.id;


--
-- Name: roles; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.roles (
    id bigint NOT NULL,
    name text,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: roles_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.roles_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: roles_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.roles_id_seq OWNED BY public.roles.id;


--
-- Name: schema_migrations; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.schema_migrations (
    version character varying NOT NULL
);


--
-- Name: site_secrets; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.site_secrets (
    id bigint NOT NULL,
    email text DEFAULT ''::text NOT NULL,
    owner_name text DEFAULT ''::text NOT NULL,
    memo text DEFAULT ''::text NOT NULL,
    site_id bigint NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: site_secrets_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.site_secrets_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: site_secrets_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.site_secrets_id_seq OWNED BY public.site_secrets.id;


--
-- Name: sites; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.sites (
    id bigint NOT NULL,
    name text NOT NULL,
    url text NOT NULL,
    updated_by bigint,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL,
    note text
);


--
-- Name: sites_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.sites_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: sites_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.sites_id_seq OWNED BY public.sites.id;


--
-- Name: typesettings; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.typesettings (
    id bigint NOT NULL,
    original_filename text,
    content text,
    comment text,
    user_id bigint NOT NULL,
    work_id bigint,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: typesettings_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.typesettings_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: typesettings_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.typesettings_id_seq OWNED BY public.typesettings.id;


--
-- Name: users; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.users (
    id bigint NOT NULL,
    email character varying DEFAULT ''::character varying NOT NULL,
    username character varying DEFAULT ''::character varying NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL,
    session_token character varying
);


--
-- Name: users_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.users_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: users_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.users_id_seq OWNED BY public.users.id;


--
-- Name: work_people; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.work_people (
    id bigint NOT NULL,
    work_id bigint NOT NULL,
    person_id bigint NOT NULL,
    role_id bigint NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: work_people_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.work_people_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: work_people_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.work_people_id_seq OWNED BY public.work_people.id;


--
-- Name: work_secrets; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.work_secrets (
    id bigint NOT NULL,
    orig_text text DEFAULT ''::text NOT NULL,
    memo text DEFAULT ''::text NOT NULL,
    work_id bigint NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: work_secrets_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.work_secrets_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: work_secrets_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.work_secrets_id_seq OWNED BY public.work_secrets.id;


--
-- Name: work_sites; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.work_sites (
    id bigint NOT NULL,
    work_id bigint NOT NULL,
    site_id bigint NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: work_sites_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.work_sites_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: work_sites_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.work_sites_id_seq OWNED BY public.work_sites.id;


--
-- Name: work_statuses; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.work_statuses (
    id bigint NOT NULL,
    name text NOT NULL,
    sort_order integer NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: work_statuses_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.work_statuses_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: work_statuses_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.work_statuses_id_seq OWNED BY public.work_statuses.id;


--
-- Name: work_workers; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.work_workers (
    id bigint NOT NULL,
    work_id bigint NOT NULL,
    worker_id bigint NOT NULL,
    worker_role_id bigint NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: work_workers_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.work_workers_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: work_workers_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.work_workers_id_seq OWNED BY public.work_workers.id;


--
-- Name: worker_roles; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.worker_roles (
    id bigint NOT NULL,
    name text,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: worker_roles_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.worker_roles_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: worker_roles_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.worker_roles_id_seq OWNED BY public.worker_roles.id;


--
-- Name: worker_secrets; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.worker_secrets (
    id bigint NOT NULL,
    worker_id bigint NOT NULL,
    email text NOT NULL,
    url text,
    note text,
    user_id bigint,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: worker_secrets_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.worker_secrets_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: worker_secrets_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.worker_secrets_id_seq OWNED BY public.worker_secrets.id;


--
-- Name: workers; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.workers (
    id bigint NOT NULL,
    name text NOT NULL,
    name_kana text NOT NULL,
    sortkey text,
    updated_by bigint,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: workers_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.workers_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: workers_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.workers_id_seq OWNED BY public.workers.id;


--
-- Name: workfile_secrets; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.workfile_secrets (
    id bigint NOT NULL,
    memo text DEFAULT ''::text NOT NULL,
    workfile_id bigint NOT NULL,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: workfile_secrets_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.workfile_secrets_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: workfile_secrets_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.workfile_secrets_id_seq OWNED BY public.workfile_secrets.id;


--
-- Name: workfiles; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.workfiles (
    id bigint NOT NULL,
    work_id bigint NOT NULL,
    filetype_id bigint NOT NULL,
    compresstype_id bigint NOT NULL,
    filesize integer,
    url text,
    filename text,
    revision_count integer DEFAULT 0 NOT NULL,
    file_encoding_id bigint NOT NULL,
    charset_id bigint NOT NULL,
    registered_on date,
    last_updated_on date,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL,
    CONSTRAINT workfiles_filename_format CHECK (((filename IS NULL) OR (filename = ''::text) OR (filename ~ '^[a-zA-Z0-9][a-zA-Z0-9._-]*$'::text)))
);


--
-- Name: workfiles_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.workfiles_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: workfiles_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.workfiles_id_seq OWNED BY public.workfiles.id;


--
-- Name: works; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.works (
    id bigint NOT NULL,
    title text NOT NULL,
    title_kana text,
    subtitle text,
    subtitle_kana text,
    collection text,
    collection_kana text,
    original_title text,
    kana_type_id bigint NOT NULL,
    author_display_name text,
    first_appearance text,
    description text,
    description_person_id bigint,
    work_status_id bigint NOT NULL,
    started_on date NOT NULL,
    copyright_flag boolean DEFAULT false NOT NULL,
    note text,
    user_id bigint NOT NULL,
    sortkey text,
    created_at timestamp(6) without time zone NOT NULL,
    updated_at timestamp(6) without time zone NOT NULL
);


--
-- Name: works_id_seq; Type: SEQUENCE; Schema: public; Owner: -
--

CREATE SEQUENCE public.works_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;


--
-- Name: works_id_seq; Type: SEQUENCE OWNED BY; Schema: public; Owner: -
--

ALTER SEQUENCE public.works_id_seq OWNED BY public.works.id;


--
-- Name: active_storage_attachments id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.active_storage_attachments ALTER COLUMN id SET DEFAULT nextval('public.active_storage_attachments_id_seq'::regclass);


--
-- Name: active_storage_blobs id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.active_storage_blobs ALTER COLUMN id SET DEFAULT nextval('public.active_storage_blobs_id_seq'::regclass);


--
-- Name: active_storage_variant_records id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.active_storage_variant_records ALTER COLUMN id SET DEFAULT nextval('public.active_storage_variant_records_id_seq'::regclass);


--
-- Name: admin_mail_secrets id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.admin_mail_secrets ALTER COLUMN id SET DEFAULT nextval('public.admin_mail_secrets_id_seq'::regclass);


--
-- Name: base_people id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.base_people ALTER COLUMN id SET DEFAULT nextval('public.base_people_id_seq'::regclass);


--
-- Name: bibclasses id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.bibclasses ALTER COLUMN id SET DEFAULT nextval('public.bibclasses_id_seq'::regclass);


--
-- Name: booktypes id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.booktypes ALTER COLUMN id SET DEFAULT nextval('public.booktypes_id_seq'::regclass);


--
-- Name: charsets id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.charsets ALTER COLUMN id SET DEFAULT nextval('public.charsets_id_seq'::regclass);


--
-- Name: compresstypes id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.compresstypes ALTER COLUMN id SET DEFAULT nextval('public.compresstypes_id_seq'::regclass);


--
-- Name: editable_contents id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.editable_contents ALTER COLUMN id SET DEFAULT nextval('public.editable_contents_id_seq'::regclass);


--
-- Name: exec_commands id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.exec_commands ALTER COLUMN id SET DEFAULT nextval('public.exec_commands_id_seq'::regclass);


--
-- Name: file_encodings id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.file_encodings ALTER COLUMN id SET DEFAULT nextval('public.file_encodings_id_seq'::regclass);


--
-- Name: filetypes id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.filetypes ALTER COLUMN id SET DEFAULT nextval('public.filetypes_id_seq'::regclass);


--
-- Name: kana_types id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.kana_types ALTER COLUMN id SET DEFAULT nextval('public.kana_types_id_seq'::regclass);


--
-- Name: news_entries id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.news_entries ALTER COLUMN id SET DEFAULT nextval('public.news_entries_id_seq'::regclass);


--
-- Name: operation_logs id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.operation_logs ALTER COLUMN id SET DEFAULT nextval('public.operation_logs_id_seq'::regclass);


--
-- Name: original_book_secrets id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.original_book_secrets ALTER COLUMN id SET DEFAULT nextval('public.original_book_secrets_id_seq'::regclass);


--
-- Name: original_books id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.original_books ALTER COLUMN id SET DEFAULT nextval('public.original_books_id_seq'::regclass);


--
-- Name: people id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.people ALTER COLUMN id SET DEFAULT nextval('public.people_id_seq'::regclass);


--
-- Name: person_secrets id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.person_secrets ALTER COLUMN id SET DEFAULT nextval('public.person_secrets_id_seq'::regclass);


--
-- Name: person_sites id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.person_sites ALTER COLUMN id SET DEFAULT nextval('public.person_sites_id_seq'::regclass);


--
-- Name: proofreads id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.proofreads ALTER COLUMN id SET DEFAULT nextval('public.proofreads_id_seq'::regclass);


--
-- Name: receipts id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.receipts ALTER COLUMN id SET DEFAULT nextval('public.receipts_id_seq'::regclass);


--
-- Name: roles id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.roles ALTER COLUMN id SET DEFAULT nextval('public.roles_id_seq'::regclass);


--
-- Name: site_secrets id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.site_secrets ALTER COLUMN id SET DEFAULT nextval('public.site_secrets_id_seq'::regclass);


--
-- Name: sites id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.sites ALTER COLUMN id SET DEFAULT nextval('public.sites_id_seq'::regclass);


--
-- Name: typesettings id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.typesettings ALTER COLUMN id SET DEFAULT nextval('public.typesettings_id_seq'::regclass);


--
-- Name: users id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.users ALTER COLUMN id SET DEFAULT nextval('public.users_id_seq'::regclass);


--
-- Name: work_people id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_people ALTER COLUMN id SET DEFAULT nextval('public.work_people_id_seq'::regclass);


--
-- Name: work_secrets id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_secrets ALTER COLUMN id SET DEFAULT nextval('public.work_secrets_id_seq'::regclass);


--
-- Name: work_sites id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_sites ALTER COLUMN id SET DEFAULT nextval('public.work_sites_id_seq'::regclass);


--
-- Name: work_statuses id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_statuses ALTER COLUMN id SET DEFAULT nextval('public.work_statuses_id_seq'::regclass);


--
-- Name: work_workers id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_workers ALTER COLUMN id SET DEFAULT nextval('public.work_workers_id_seq'::regclass);


--
-- Name: worker_roles id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.worker_roles ALTER COLUMN id SET DEFAULT nextval('public.worker_roles_id_seq'::regclass);


--
-- Name: worker_secrets id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.worker_secrets ALTER COLUMN id SET DEFAULT nextval('public.worker_secrets_id_seq'::regclass);


--
-- Name: workers id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.workers ALTER COLUMN id SET DEFAULT nextval('public.workers_id_seq'::regclass);


--
-- Name: workfile_secrets id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.workfile_secrets ALTER COLUMN id SET DEFAULT nextval('public.workfile_secrets_id_seq'::regclass);


--
-- Name: workfiles id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.workfiles ALTER COLUMN id SET DEFAULT nextval('public.workfiles_id_seq'::regclass);


--
-- Name: works id; Type: DEFAULT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.works ALTER COLUMN id SET DEFAULT nextval('public.works_id_seq'::regclass);


--
-- Name: active_storage_attachments active_storage_attachments_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.active_storage_attachments
    ADD CONSTRAINT active_storage_attachments_pkey PRIMARY KEY (id);


--
-- Name: active_storage_blobs active_storage_blobs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.active_storage_blobs
    ADD CONSTRAINT active_storage_blobs_pkey PRIMARY KEY (id);


--
-- Name: active_storage_variant_records active_storage_variant_records_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.active_storage_variant_records
    ADD CONSTRAINT active_storage_variant_records_pkey PRIMARY KEY (id);


--
-- Name: admin_mail_secrets admin_mail_secrets_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.admin_mail_secrets
    ADD CONSTRAINT admin_mail_secrets_pkey PRIMARY KEY (id);


--
-- Name: ar_internal_metadata ar_internal_metadata_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.ar_internal_metadata
    ADD CONSTRAINT ar_internal_metadata_pkey PRIMARY KEY (key);


--
-- Name: base_people base_people_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.base_people
    ADD CONSTRAINT base_people_pkey PRIMARY KEY (id);


--
-- Name: bibclasses bibclasses_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.bibclasses
    ADD CONSTRAINT bibclasses_pkey PRIMARY KEY (id);


--
-- Name: booktypes booktypes_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.booktypes
    ADD CONSTRAINT booktypes_pkey PRIMARY KEY (id);


--
-- Name: charsets charsets_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.charsets
    ADD CONSTRAINT charsets_pkey PRIMARY KEY (id);


--
-- Name: compresstypes compresstypes_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.compresstypes
    ADD CONSTRAINT compresstypes_pkey PRIMARY KEY (id);


--
-- Name: editable_contents editable_contents_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.editable_contents
    ADD CONSTRAINT editable_contents_pkey PRIMARY KEY (id);


--
-- Name: exec_commands exec_commands_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.exec_commands
    ADD CONSTRAINT exec_commands_pkey PRIMARY KEY (id);


--
-- Name: file_encodings file_encodings_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.file_encodings
    ADD CONSTRAINT file_encodings_pkey PRIMARY KEY (id);


--
-- Name: filetypes filetypes_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.filetypes
    ADD CONSTRAINT filetypes_pkey PRIMARY KEY (id);


--
-- Name: kana_types kana_types_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.kana_types
    ADD CONSTRAINT kana_types_pkey PRIMARY KEY (id);


--
-- Name: news_entries news_entries_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.news_entries
    ADD CONSTRAINT news_entries_pkey PRIMARY KEY (id);


--
-- Name: operation_logs operation_logs_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.operation_logs
    ADD CONSTRAINT operation_logs_pkey PRIMARY KEY (id);


--
-- Name: original_book_secrets original_book_secrets_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.original_book_secrets
    ADD CONSTRAINT original_book_secrets_pkey PRIMARY KEY (id);


--
-- Name: original_books original_books_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.original_books
    ADD CONSTRAINT original_books_pkey PRIMARY KEY (id);


--
-- Name: people people_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.people
    ADD CONSTRAINT people_pkey PRIMARY KEY (id);


--
-- Name: person_secrets person_secrets_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.person_secrets
    ADD CONSTRAINT person_secrets_pkey PRIMARY KEY (id);


--
-- Name: person_sites person_sites_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.person_sites
    ADD CONSTRAINT person_sites_pkey PRIMARY KEY (id);


--
-- Name: proofreads proofreads_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.proofreads
    ADD CONSTRAINT proofreads_pkey PRIMARY KEY (id);


--
-- Name: receipts receipts_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.receipts
    ADD CONSTRAINT receipts_pkey PRIMARY KEY (id);


--
-- Name: roles roles_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.roles
    ADD CONSTRAINT roles_pkey PRIMARY KEY (id);


--
-- Name: schema_migrations schema_migrations_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.schema_migrations
    ADD CONSTRAINT schema_migrations_pkey PRIMARY KEY (version);


--
-- Name: site_secrets site_secrets_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.site_secrets
    ADD CONSTRAINT site_secrets_pkey PRIMARY KEY (id);


--
-- Name: sites sites_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.sites
    ADD CONSTRAINT sites_pkey PRIMARY KEY (id);


--
-- Name: typesettings typesettings_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.typesettings
    ADD CONSTRAINT typesettings_pkey PRIMARY KEY (id);


--
-- Name: users users_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.users
    ADD CONSTRAINT users_pkey PRIMARY KEY (id);


--
-- Name: work_people work_people_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_people
    ADD CONSTRAINT work_people_pkey PRIMARY KEY (id);


--
-- Name: work_secrets work_secrets_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_secrets
    ADD CONSTRAINT work_secrets_pkey PRIMARY KEY (id);


--
-- Name: work_sites work_sites_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_sites
    ADD CONSTRAINT work_sites_pkey PRIMARY KEY (id);


--
-- Name: work_statuses work_statuses_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_statuses
    ADD CONSTRAINT work_statuses_pkey PRIMARY KEY (id);


--
-- Name: work_workers work_workers_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_workers
    ADD CONSTRAINT work_workers_pkey PRIMARY KEY (id);


--
-- Name: worker_roles worker_roles_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.worker_roles
    ADD CONSTRAINT worker_roles_pkey PRIMARY KEY (id);


--
-- Name: worker_secrets worker_secrets_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.worker_secrets
    ADD CONSTRAINT worker_secrets_pkey PRIMARY KEY (id);


--
-- Name: workers workers_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.workers
    ADD CONSTRAINT workers_pkey PRIMARY KEY (id);


--
-- Name: workfile_secrets workfile_secrets_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.workfile_secrets
    ADD CONSTRAINT workfile_secrets_pkey PRIMARY KEY (id);


--
-- Name: workfiles workfiles_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.workfiles
    ADD CONSTRAINT workfiles_pkey PRIMARY KEY (id);


--
-- Name: works works_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.works
    ADD CONSTRAINT works_pkey PRIMARY KEY (id);


--
-- Name: index_active_storage_attachments_on_blob_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_active_storage_attachments_on_blob_id ON public.active_storage_attachments USING btree (blob_id);


--
-- Name: index_active_storage_attachments_uniqueness; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX index_active_storage_attachments_uniqueness ON public.active_storage_attachments USING btree (record_type, record_id, name, blob_id);


--
-- Name: index_active_storage_blobs_on_key; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX index_active_storage_blobs_on_key ON public.active_storage_blobs USING btree (key);


--
-- Name: index_active_storage_variant_records_uniqueness; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX index_active_storage_variant_records_uniqueness ON public.active_storage_variant_records USING btree (blob_id, variation_digest);


--
-- Name: index_admin_mail_secrets_on_worker_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_admin_mail_secrets_on_worker_id ON public.admin_mail_secrets USING btree (worker_id);


--
-- Name: index_base_people_on_original_person_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_base_people_on_original_person_id ON public.base_people USING btree (original_person_id);


--
-- Name: index_base_people_on_person_id; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX index_base_people_on_person_id ON public.base_people USING btree (person_id);


--
-- Name: index_editable_contents_on_area_name_and_key; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_editable_contents_on_area_name_and_key ON public.editable_contents USING btree (area_name, key);


--
-- Name: index_editable_contents_on_area_name_and_key_and_status; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_editable_contents_on_area_name_and_key_and_status ON public.editable_contents USING btree (area_name, key, status);


--
-- Name: index_operation_logs_on_created_at; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_operation_logs_on_created_at ON public.operation_logs USING btree (created_at);


--
-- Name: index_operation_logs_on_user_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_operation_logs_on_user_id ON public.operation_logs USING btree (user_id);


--
-- Name: index_original_book_secrets_on_original_book_id; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX index_original_book_secrets_on_original_book_id ON public.original_book_secrets USING btree (original_book_id);


--
-- Name: index_original_books_on_booktype_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_original_books_on_booktype_id ON public.original_books USING btree (booktype_id);


--
-- Name: index_original_books_on_work_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_original_books_on_work_id ON public.original_books USING btree (work_id);


--
-- Name: index_person_secrets_on_person_id; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX index_person_secrets_on_person_id ON public.person_secrets USING btree (person_id);


--
-- Name: index_person_sites_on_person_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_person_sites_on_person_id ON public.person_sites USING btree (person_id);


--
-- Name: index_person_sites_on_person_id_and_site_id; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX index_person_sites_on_person_id_and_site_id ON public.person_sites USING btree (person_id, site_id);


--
-- Name: index_person_sites_on_site_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_person_sites_on_site_id ON public.person_sites USING btree (site_id);


--
-- Name: index_proofreads_on_person_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_proofreads_on_person_id ON public.proofreads USING btree (person_id);


--
-- Name: index_proofreads_on_work_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_proofreads_on_work_id ON public.proofreads USING btree (work_id);


--
-- Name: index_receipts_on_work_status_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_receipts_on_work_status_id ON public.receipts USING btree (work_status_id);


--
-- Name: index_site_secrets_on_site_id; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX index_site_secrets_on_site_id ON public.site_secrets USING btree (site_id);


--
-- Name: index_typesettings_on_user_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_typesettings_on_user_id ON public.typesettings USING btree (user_id);


--
-- Name: index_typesettings_on_work_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_typesettings_on_work_id ON public.typesettings USING btree (work_id);


--
-- Name: index_users_on_email; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX index_users_on_email ON public.users USING btree (email);


--
-- Name: index_users_on_username; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX index_users_on_username ON public.users USING btree (username);


--
-- Name: index_work_people_on_person_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_work_people_on_person_id ON public.work_people USING btree (person_id);


--
-- Name: index_work_people_on_role_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_work_people_on_role_id ON public.work_people USING btree (role_id);


--
-- Name: index_work_people_on_work_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_work_people_on_work_id ON public.work_people USING btree (work_id);


--
-- Name: index_work_people_on_work_id_and_person_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_work_people_on_work_id_and_person_id ON public.work_people USING btree (work_id, person_id);


--
-- Name: index_work_people_on_work_id_and_person_id_and_role_id; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX index_work_people_on_work_id_and_person_id_and_role_id ON public.work_people USING btree (work_id, person_id, role_id);


--
-- Name: index_work_people_on_work_id_and_role_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_work_people_on_work_id_and_role_id ON public.work_people USING btree (work_id, role_id);


--
-- Name: index_work_secrets_on_work_id; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX index_work_secrets_on_work_id ON public.work_secrets USING btree (work_id);


--
-- Name: index_work_sites_on_site_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_work_sites_on_site_id ON public.work_sites USING btree (site_id);


--
-- Name: index_work_sites_on_work_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_work_sites_on_work_id ON public.work_sites USING btree (work_id);


--
-- Name: index_work_sites_on_work_id_and_site_id; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX index_work_sites_on_work_id_and_site_id ON public.work_sites USING btree (work_id, site_id);


--
-- Name: index_work_workers_on_work_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_work_workers_on_work_id ON public.work_workers USING btree (work_id);


--
-- Name: index_work_workers_on_work_id_and_worker_id_and_worker_role_id; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX index_work_workers_on_work_id_and_worker_id_and_worker_role_id ON public.work_workers USING btree (work_id, worker_id, worker_role_id);


--
-- Name: index_work_workers_on_worker_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_work_workers_on_worker_id ON public.work_workers USING btree (worker_id);


--
-- Name: index_work_workers_on_worker_role_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_work_workers_on_worker_role_id ON public.work_workers USING btree (worker_role_id);


--
-- Name: index_worker_secrets_on_user_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_worker_secrets_on_user_id ON public.worker_secrets USING btree (user_id);


--
-- Name: index_worker_secrets_on_worker_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_worker_secrets_on_worker_id ON public.worker_secrets USING btree (worker_id);


--
-- Name: index_workfile_secrets_on_workfile_id; Type: INDEX; Schema: public; Owner: -
--

CREATE UNIQUE INDEX index_workfile_secrets_on_workfile_id ON public.workfile_secrets USING btree (workfile_id);


--
-- Name: index_workfiles_on_charset_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_workfiles_on_charset_id ON public.workfiles USING btree (charset_id);


--
-- Name: index_workfiles_on_compresstype_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_workfiles_on_compresstype_id ON public.workfiles USING btree (compresstype_id);


--
-- Name: index_workfiles_on_file_encoding_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_workfiles_on_file_encoding_id ON public.workfiles USING btree (file_encoding_id);


--
-- Name: index_workfiles_on_filetype_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_workfiles_on_filetype_id ON public.workfiles USING btree (filetype_id);


--
-- Name: index_workfiles_on_work_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_workfiles_on_work_id ON public.workfiles USING btree (work_id);


--
-- Name: index_works_on_kana_type_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_works_on_kana_type_id ON public.works USING btree (kana_type_id);


--
-- Name: index_works_on_user_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_works_on_user_id ON public.works USING btree (user_id);


--
-- Name: index_works_on_work_status_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX index_works_on_work_status_id ON public.works USING btree (work_status_id);


--
-- Name: work_sites fk_rails_014fe3e0d4; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_sites
    ADD CONSTRAINT fk_rails_014fe3e0d4 FOREIGN KEY (work_id) REFERENCES public.works(id);


--
-- Name: work_workers fk_rails_065673fe06; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_workers
    ADD CONSTRAINT fk_rails_065673fe06 FOREIGN KEY (worker_role_id) REFERENCES public.worker_roles(id);


--
-- Name: workfiles fk_rails_074d511cd6; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.workfiles
    ADD CONSTRAINT fk_rails_074d511cd6 FOREIGN KEY (compresstype_id) REFERENCES public.compresstypes(id);


--
-- Name: receipts fk_rails_0f74335123; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.receipts
    ADD CONSTRAINT fk_rails_0f74335123 FOREIGN KEY (work_status_id) REFERENCES public.work_statuses(id);


--
-- Name: person_sites fk_rails_10b07d7113; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.person_sites
    ADD CONSTRAINT fk_rails_10b07d7113 FOREIGN KEY (site_id) REFERENCES public.sites(id);


--
-- Name: original_book_secrets fk_rails_291dba6726; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.original_book_secrets
    ADD CONSTRAINT fk_rails_291dba6726 FOREIGN KEY (original_book_id) REFERENCES public.original_books(id);


--
-- Name: work_people fk_rails_2b0a32123f; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_people
    ADD CONSTRAINT fk_rails_2b0a32123f FOREIGN KEY (person_id) REFERENCES public.people(id);


--
-- Name: work_workers fk_rails_308056dcae; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_workers
    ADD CONSTRAINT fk_rails_308056dcae FOREIGN KEY (work_id) REFERENCES public.works(id);


--
-- Name: original_books fk_rails_3a262d77e5; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.original_books
    ADD CONSTRAINT fk_rails_3a262d77e5 FOREIGN KEY (work_id) REFERENCES public.works(id);


--
-- Name: workfile_secrets fk_rails_4a6dfd2aae; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.workfile_secrets
    ADD CONSTRAINT fk_rails_4a6dfd2aae FOREIGN KEY (workfile_id) REFERENCES public.workfiles(id);


--
-- Name: person_secrets fk_rails_4cac8638f8; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.person_secrets
    ADD CONSTRAINT fk_rails_4cac8638f8 FOREIGN KEY (person_id) REFERENCES public.people(id);


--
-- Name: work_people fk_rails_58ed8cd8df; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_people
    ADD CONSTRAINT fk_rails_58ed8cd8df FOREIGN KEY (work_id) REFERENCES public.works(id);


--
-- Name: workfiles fk_rails_5f3ff0cc84; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.workfiles
    ADD CONSTRAINT fk_rails_5f3ff0cc84 FOREIGN KEY (filetype_id) REFERENCES public.filetypes(id);


--
-- Name: workfiles fk_rails_62cf3e7c97; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.workfiles
    ADD CONSTRAINT fk_rails_62cf3e7c97 FOREIGN KEY (work_id) REFERENCES public.works(id);


--
-- Name: work_sites fk_rails_6f91c5756c; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_sites
    ADD CONSTRAINT fk_rails_6f91c5756c FOREIGN KEY (site_id) REFERENCES public.sites(id);


--
-- Name: proofreads fk_rails_857449a73f; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.proofreads
    ADD CONSTRAINT fk_rails_857449a73f FOREIGN KEY (person_id) REFERENCES public.people(id);


--
-- Name: work_workers fk_rails_8d51ee3bbc; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_workers
    ADD CONSTRAINT fk_rails_8d51ee3bbc FOREIGN KEY (worker_id) REFERENCES public.workers(id);


--
-- Name: base_people fk_rails_8e04a45e0c; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.base_people
    ADD CONSTRAINT fk_rails_8e04a45e0c FOREIGN KEY (original_person_id) REFERENCES public.people(id);


--
-- Name: active_storage_variant_records fk_rails_993965df05; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.active_storage_variant_records
    ADD CONSTRAINT fk_rails_993965df05 FOREIGN KEY (blob_id) REFERENCES public.active_storage_blobs(id);


--
-- Name: workfiles fk_rails_ac9d522893; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.workfiles
    ADD CONSTRAINT fk_rails_ac9d522893 FOREIGN KEY (charset_id) REFERENCES public.charsets(id);


--
-- Name: site_secrets fk_rails_af1b9c955d; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.site_secrets
    ADD CONSTRAINT fk_rails_af1b9c955d FOREIGN KEY (site_id) REFERENCES public.sites(id);


--
-- Name: works fk_rails_b0861650a2; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.works
    ADD CONSTRAINT fk_rails_b0861650a2 FOREIGN KEY (kana_type_id) REFERENCES public.kana_types(id);


--
-- Name: original_books fk_rails_b1efc42354; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.original_books
    ADD CONSTRAINT fk_rails_b1efc42354 FOREIGN KEY (booktype_id) REFERENCES public.booktypes(id);


--
-- Name: base_people fk_rails_be584bea2c; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.base_people
    ADD CONSTRAINT fk_rails_be584bea2c FOREIGN KEY (person_id) REFERENCES public.people(id);


--
-- Name: active_storage_attachments fk_rails_c3b3935057; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.active_storage_attachments
    ADD CONSTRAINT fk_rails_c3b3935057 FOREIGN KEY (blob_id) REFERENCES public.active_storage_blobs(id);


--
-- Name: typesettings fk_rails_cfd51f224b; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.typesettings
    ADD CONSTRAINT fk_rails_cfd51f224b FOREIGN KEY (user_id) REFERENCES public.users(id);


--
-- Name: work_people fk_rails_d2022a0434; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_people
    ADD CONSTRAINT fk_rails_d2022a0434 FOREIGN KEY (role_id) REFERENCES public.roles(id);


--
-- Name: workfiles fk_rails_e3add28004; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.workfiles
    ADD CONSTRAINT fk_rails_e3add28004 FOREIGN KEY (file_encoding_id) REFERENCES public.file_encodings(id);


--
-- Name: works fk_rails_f493dedf9e; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.works
    ADD CONSTRAINT fk_rails_f493dedf9e FOREIGN KEY (work_status_id) REFERENCES public.work_statuses(id);


--
-- Name: work_secrets fk_rails_f767fbc394; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.work_secrets
    ADD CONSTRAINT fk_rails_f767fbc394 FOREIGN KEY (work_id) REFERENCES public.works(id);


--
-- Name: person_sites fk_rails_f9ba216de5; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.person_sites
    ADD CONSTRAINT fk_rails_f9ba216de5 FOREIGN KEY (person_id) REFERENCES public.people(id);


--
-- Name: proofreads fk_rails_fad553dab1; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.proofreads
    ADD CONSTRAINT fk_rails_fad553dab1 FOREIGN KEY (work_id) REFERENCES public.works(id);


--
-- Name: typesettings fk_rails_fd3c3c9267; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.typesettings
    ADD CONSTRAINT fk_rails_fd3c3c9267 FOREIGN KEY (work_id) REFERENCES public.works(id);


--
-- PostgreSQL database dump complete
--


