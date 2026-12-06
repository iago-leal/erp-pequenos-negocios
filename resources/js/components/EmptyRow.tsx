export default function EmptyRow({ columns, message }: { columns: number; message: string }) {
    return (
        <tr>
            <td colSpan={columns} className="px-4 py-10 text-center text-sm text-zinc-500">
                {message}
            </td>
        </tr>
    );
}
