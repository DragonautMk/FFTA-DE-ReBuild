/* EUR Thumb routine at 0x08072338. Read the byte at the caller's address. */
unsigned ffta_eur_load_byte(const unsigned char *address)
{
    return *address;
}
